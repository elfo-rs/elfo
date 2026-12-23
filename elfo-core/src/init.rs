use std::{
    future::Future,
    sync::Arc,
    time::{Duration, SystemTime},
};

use futures::future::join_all;
use parking_lot::Mutex;
use tokio::{
    pin, select,
    sync::oneshot,
    time::{sleep, timeout},
};
use tracing::{error, info, warn};

use elfo_utils::time::Instant;

#[cfg(target_os = "linux")]
use crate::{
    memory_tracker::{MemoryCheckResult, MemoryTracker},
    time::Interval,
};

use crate::{
    ActorGroup,
    actor::ActorMeta,
    actor_status::ActorStatus,
    addr::Addr,
    context::Context,
    demux::Demux,
    errors::{RequestError, StartError, StartGroupError},
    message,
    messages::{StartEntrypoint, Terminate, TerminateReason, UpdateConfig},
    msg,
    scope::{Scope, ScopeGroupShared},
    signal::{Signal, SignalKind},
    topology::{SYSTEM_INIT_GROUP_NAME, Topology},
    tracing::TraceId,
};

type Result<T, E = StartError> = std::result::Result<T, E>;
type InitContext = Context<Config>;

async fn start_entrypoints(
    ctx: &InitContext,
    topology: &Topology,
    is_check_only: bool,
) -> Result<()> {
    let futures = topology
        .locals()
        .filter(|group| group.is_entrypoint)
        .map(|group| async move {
            let response = ctx
                .request_to(
                    group.addr,
                    UpdateConfig {
                        config: Default::default(),
                    },
                )
                .resolve()
                .await;
            match response {
                Ok(Ok(())) => Ok(()),
                Ok(Err(e)) => Err(StartError::single(group.name.clone(), e.reason)),
                Err(RequestError::Ignored) | Err(RequestError::Failed) => Err(StartError::single(
                    group.name.clone(),
                    "config cannot be delivered to the entrypoint".into(),
                )),
            }?;

            let response = ctx
                .request_to(group.addr, StartEntrypoint { is_check_only })
                .resolve()
                .await;
            match response {
                Ok(Ok(())) => Ok(()),
                Ok(Err(e)) => {
                    let group_errors: Vec<StartGroupError> = e
                        .errors
                        .into_iter()
                        .map(|e| StartGroupError {
                            group: e.group,
                            reason: e.reason,
                        })
                        .collect();
                    Err(StartError::multiple(group_errors))
                }
                Err(RequestError::Ignored) | Err(RequestError::Failed) => Err(StartError::single(
                    group.name,
                    "starting message cannot be delivered to the entrypoint".into(),
                )),
            }
        });

    let errors: Vec<StartGroupError> = futures::future::join_all(futures)
        .await
        .into_iter()
        .filter_map(Result::err)
        .flat_map(|e| e.errors.into_iter())
        .collect();

    if errors.is_empty() {
        Ok(())
    } else {
        Err(StartError::multiple(errors))
    }
}

/// Starts a node with the provided topology.
///
/// # Panics
///
/// Panics if the system cannot initialize.
/// Usually, it happens because of an invalid config.
pub async fn start(topology: Topology) {
    try_start(topology).await.expect("cannot start")
}

/// The same as `start()`, but returns an error rather than panics.
pub async fn try_start(topology: Topology) -> Result<()> {
    check_messages_uniqueness()?;

    #[cfg(feature = "test-util")]
    warn!("elfo is compiled with `test-util` feature, it may affect performance");

    let res = do_start(topology, false, exec).await;

    if res.is_err() {
        // XXX: give enough time to the logger.
        sleep(Duration::from_millis(500)).await;
    }

    res
}

/// Starts node in "check only" mode. Entrypoints are started, then the system
/// is immediately gracefully terminated.
pub async fn check_only(topology: Topology) -> Result<()> {
    check_messages_uniqueness()?;

    // The logger is not supposed to be initialized in this mode, so we do not
    // wait for it before exiting.
    do_start(topology, true, |ctx, topology| {
        terminate(ctx, topology, TerminateReason::Unknown)
    })
    .await
}

/// Checks that all messages are unique by `(protocol, name)` pair.
/// If there are duplicates, returns an error.
///
/// It's called automatically by `(try_)start()` and `check_only()`,
/// but still provided in order to being called manually in service tests.
#[instability::unstable]
pub fn check_messages_uniqueness() -> Result<()> {
    message::check_uniqueness().map_err(|duplicates| {
        let errors = duplicates
            .into_iter()
            .map(|(protocol, name)| StartGroupError {
                group: SYSTEM_INIT_GROUP_NAME.into(),
                reason: format!("message `{protocol}/{name}` is defined several times"),
            })
            .collect();

        StartError::multiple(errors)
    })
}

#[doc(hidden)]
pub async fn do_start<F>(
    topology: Topology,
    is_check_only: bool,
    and_then: impl Send + 'static + FnOnce(InitContext, Topology) -> F,
) -> Result<F::Output>
where
    F: Send + Future<Output: Send> + 'static,
{
    instant_clock_calibration();

    let (rtx, rrx) = oneshot::channel();
    let rtx = Arc::new(Mutex::new(Some(rtx)));
    let and_then = Arc::new(Mutex::new(Some(and_then)));

    let init_topology = topology.clone();
    let blueprint = ActorGroup::new().config::<Config>().exec(move |ctx| {
        let topology = init_topology.clone();
        let rtx = Arc::clone(&rtx);
        let and_then = Arc::clone(&and_then);

        let rtx = rtx
            .lock()
            .take()
            .unwrap_or_else(|| panic!("{SYSTEM_INIT_GROUP_NAME} must be started only once"));
        let and_then = and_then.lock().take().unwrap();

        async move {
            let result: Result<F::Output> = async {
                start_entrypoints(&ctx, &topology, is_check_only).await?;
                Ok(and_then(ctx, topology).await)
            }
            .await;

            _ = rtx.send(result);
        }
    });
    let addr = topology.mount_init(blueprint);

    start_init(&topology, addr).await?;

    match rrx.await {
        Ok(r) => r,
        Err(..) => Err(StartError::single(
            SYSTEM_INIT_GROUP_NAME.into(),
            format!("{SYSTEM_INIT_GROUP_NAME} terminated unexpectedly"),
        )),
    }
}

async fn start_init(topology: &Topology, init_addr: Addr) -> Result<()> {
    let meta = Arc::new(ActorMeta {
        group: SYSTEM_INIT_GROUP_NAME.into(),
        key: "_".into(),
    });

    let scope_shared = Arc::new(ScopeGroupShared::new(
        topology.node_no(),
        topology.launch_id(),
        init_addr,
    ));

    let ctx = Context::new(topology.book.clone(), Demux::default());
    Scope::new(TraceId::generate(), Addr::NULL, meta, scope_shared)
        .within(ctx.send_to(
            init_addr,
            UpdateConfig {
                config: Default::default(),
            },
        ))
        .await
        .map_err(|_| {
            StartError::single(
                SYSTEM_INIT_GROUP_NAME.into(),
                "cannot deliver initial config to system.init".into(),
            )
        })
}

#[message]
struct TerminateSystem(TerminateReason);

#[message]
struct CheckMemoryUsageTick;

/// Configuration for the `system.init` actor.
///
/// Controls actor-group termination and periodic memory usage checks.
/// Memory-related settings are used only on Linux.
#[derive(Debug, serde::Deserialize)]
#[non_exhaustive]
pub struct Config {
    #[serde(
        with = "humantime_serde",
        default = "default_send_closing_terminate_after"
    )]
    pub send_closing_terminate_after: Duration,
    #[serde(
        with = "humantime_serde",
        default = "default_stop_group_termination_after"
    )]
    pub stop_group_termination_after: Duration,
    #[serde(default = "default_max_memory_usage_ratio")]
    pub max_memory_usage_ratio: f64,
    #[serde(
        with = "humantime_serde",
        default = "default_check_memory_usage_interval"
    )]
    pub check_memory_usage_interval: Duration,
}

fn default_send_closing_terminate_after() -> Duration {
    Duration::from_secs(25)
}

fn default_stop_group_termination_after() -> Duration {
    Duration::from_secs(35)
}

fn default_max_memory_usage_ratio() -> f64 {
    0.9
}

fn default_check_memory_usage_interval() -> Duration {
    Duration::from_secs(3)
}

impl Default for Config {
    fn default() -> Self {
        Self {
            send_closing_terminate_after: default_send_closing_terminate_after(),
            stop_group_termination_after: default_stop_group_termination_after(),
            max_memory_usage_ratio: default_max_memory_usage_ratio(),
            check_memory_usage_interval: default_check_memory_usage_interval(),
        }
    }
}

#[cfg(target_os = "linux")]
fn create_memory_tracker(config: &Config) -> Option<MemoryTracker> {
    match MemoryTracker::new(config.max_memory_usage_ratio) {
        Ok(tracker) => Some(tracker),
        Err(err) => {
            warn!(error = %err, "memory tracker is unavailable, disabled");
            None
        }
    }
}

async fn exec(mut ctx: Context<Config>, topology: Topology) {
    emit_start_time();

    ctx.attach(Signal::new(
        SignalKind::UnixTerminate,
        TerminateSystem(TerminateReason::Signal(SignalKind::UnixTerminate)),
    ));
    ctx.attach(Signal::new(
        SignalKind::UnixInterrupt,
        TerminateSystem(TerminateReason::Signal(SignalKind::UnixInterrupt)),
    ));
    ctx.attach(Signal::new(
        SignalKind::WindowsCtrlC,
        TerminateSystem(TerminateReason::Signal(SignalKind::WindowsCtrlC)),
    ));

    #[cfg(target_os = "linux")]
    let (mut memory_tracker, memory_check_interval) = {
        let interval = ctx.attach(Interval::new(CheckMemoryUsageTick));
        let tracker = create_memory_tracker(ctx.config());
        if tracker.is_some() {
            interval.start(ctx.config().check_memory_usage_interval);
        }
        (tracker, interval)
    };

    let mut oom_prevented = false;
    let mut terminate_reason = TerminateReason::Unknown;

    while let Some(envelope) = ctx.recv().await {
        msg!(match &envelope {
            TerminateSystem(reason) => {
                terminate_reason = reason.clone();
                break;
            }
        });

        #[cfg(target_os = "linux")]
        if envelope.is::<crate::messages::ConfigUpdated>() {
            let was_enabled = memory_tracker.is_some();
            memory_tracker = create_memory_tracker(ctx.config());
            if memory_tracker.is_some() {
                let period = ctx.config().check_memory_usage_interval;
                if was_enabled {
                    memory_check_interval.set_period(period);
                } else {
                    memory_check_interval.start(period);
                }
            }
        }

        #[cfg(target_os = "linux")]
        if envelope.is::<CheckMemoryUsageTick>() {
            match memory_tracker.as_ref().map(|mt| mt.check()) {
                Some(Ok(MemoryCheckResult::Passed)) | None => {}
                Some(Ok(MemoryCheckResult::Failed(stats))) => {
                    let percents_of_total =
                        |x| ((x as f64) / (stats.total as f64) * 100.).round() as u64;
                    let used = percents_of_total(stats.used);
                    let available = percents_of_total(stats.available);
                    error!(
                        total = stats.total,
                        used_pct = used,
                        available_pct = available,
                        "maximum memory usage is reached, forcibly terminating"
                    );

                    let _ = ctx.try_send_to(ctx.addr(), TerminateSystem(TerminateReason::Oom));
                    oom_prevented = true;
                }
                Some(Err(err)) => {
                    warn!(error = %err, "memory tracker cannot check memory usage");
                }
            }
        }
    }

    ctx.set_status(ActorStatus::TERMINATING);

    let termination = terminate(ctx.clone(), topology, terminate_reason);
    pin!(termination);

    loop {
        select! {
            _ = &mut termination => return,
            Some(envelope) = ctx.recv() => {
                if !envelope.is::<TerminateSystem>() {
                    continue;
                }

                if oom_prevented {
                    // Skip the first signal after OOM prevented.
                    oom_prevented = false;
                } else {
                    // `Ctrl-C` has been pressed again. Terminate immediately.
                    // TODO: `Terminate::closing` on second `Ctrl-C`
                    return;
                }
            }
        }
    }
}

async fn terminate(ctx: InitContext, topology: Topology, reason: TerminateReason) {
    let mut stop_order_list = topology
        .locals()
        .map(|group| group.stop_order)
        .collect::<Vec<_>>();

    stop_order_list.sort_unstable();
    stop_order_list.dedup();

    for stop_order in stop_order_list {
        info!(%stop_order, "terminating groups");
        terminate_groups(&ctx, &topology, stop_order, reason.clone()).await;
    }
}

async fn terminate_groups(
    ctx: &InitContext,
    topology: &Topology,
    stop_order: i8,
    reason: TerminateReason,
) {
    let futures = topology
        .locals()
        .filter(|group| group.stop_order == stop_order)
        .zip(core::iter::repeat(reason))
        .map(|(group, reason)| async move {
            let started_at = Instant::now();
            select! {
                _ = terminate_group(ctx, group.addr, group.name.clone(), started_at, reason) => {},
                _ = watch_group(ctx, group.addr, group.name, started_at) => {},
            }
        })
        .collect::<Vec<_>>();

    join_all(futures).await;
}

async fn terminate_group(
    ctx: &InitContext,
    addr: Addr,
    name: String,
    started_at: Instant,
    reason: TerminateReason,
) {
    // Terminate::default

    info!(group = %name, "sending polite Terminate");
    let fut = ctx.send_to(addr, Terminate::default().with_reason(reason));

    let send_closing_terminate_after = ctx.config().send_closing_terminate_after;
    let stop_group_termination_after = ctx.config().stop_group_termination_after;

    if timeout(send_closing_terminate_after, fut).await.is_ok() {
        let elapsed = started_at.elapsed();
        if let Some(delta) = send_closing_terminate_after.checked_sub(elapsed) {
            sleep(delta).await;
        }
    } else {
        warn!(group = %name, "failed to deliver polite Terminate, some actors are too busy");
    }

    // Terminate::closing

    warn!(
        message = "actor group hasn't finished yet, sending closing Terminate",
        group = %name,
        elapsed = ?started_at.elapsed(),
    );
    let fut = ctx.send_to(addr, Terminate::closing());

    if timeout(stop_group_termination_after, fut).await.is_ok() {
        let elapsed = started_at.elapsed();
        if let Some(delta) = stop_group_termination_after.checked_sub(elapsed) {
            sleep(delta).await;
        }
    } else {
        warn!(group = %name, "failed to deliver closing Terminate");
    }

    error!(
        message = "failed to terminate an actor group, skipped",
        group = %name,
        elapsed = ?started_at.elapsed(),
    );
}

async fn watch_group(ctx: &InitContext, addr: Addr, name: String, started_at: Instant) {
    ctx.finished(addr).await;

    info!(
        message = "actor group finished",
        group = %name,
        elapsed = ?started_at.elapsed(),
    );
}

fn instant_clock_calibration() {
    // Perform the clock calibration if needed.
    std::hint::black_box(Instant::now());
}

fn emit_start_time() {
    metrics::register_gauge!(
        "elfo_start_time_seconds",
        metrics::Unit::Seconds,
        "Start time of the elfo system since unix epoch in seconds",
    );

    let unix_time = SystemTime::now()
        .duration_since(SystemTime::UNIX_EPOCH)
        .unwrap_or_default()
        .as_secs_f64();

    metrics::gauge!("elfo_start_time_seconds", unix_time);
}

#[cfg(test)]
mod tests {
    use super::*;

    use elfo_utils::time::{InstantMock, with_instant_mock_async};
    use serde::Deserialize;
    use tokio::sync::mpsc;

    use crate::{ActorGroup, ActorStatusKind, TerminationPolicy, config::AnyConfig};

    async fn sleep(mock: &InstantMock, dur: Duration) {
        mock.advance(dur);
        tokio::time::sleep(dur).await;
    }

    fn config(secs: u64) -> AnyConfig {
        AnyConfig::deserialize(toml::toml! {
            send_closing_terminate_after = (format!("{secs}s"))
            stop_group_termination_after = (format!("{}s", secs * 2))
        })
        .unwrap()
    }

    #[tokio::test(start_paused = true)]
    async fn smoke() {
        const SEND_CLOSING_AFTER: Duration = Duration::from_secs(1);
        const STOP_GROUP_AFTER: Duration = Duration::from_secs(2);

        let (tx, mut rx) = mpsc::unbounded_channel();
        let group = ActorGroup::new()
            .termination_policy(TerminationPolicy::manually())
            .exec(move |mut ctx| {
                let tx = tx.clone();
                async move {
                    while let Some(envelope) = ctx.recv().await {
                        msg!(match envelope {
                            Terminate => {
                                let _ = tx.send(tokio::time::Instant::now());
                            }
                            _ => {}
                        });
                    }
                    let _ = tx.send(tokio::time::Instant::now());
                }
            });

        let topology = Topology::empty();
        let test_group = topology.local("test.terminate");
        let test_addr = test_group.addr();
        test_group.mount(group);

        let started_at = tokio::time::Instant::now();
        let closed_at = timeout(
            Duration::from_secs(5),
            do_start(topology, false, move |ctx, topology| {
                with_instant_mock_async(move |mock| async move {
                    let init_addr = topology
                        .locals()
                        .find(|group| group.is_init())
                        .expect("missing init group")
                        .addr;
                    let updater_ctx = ctx.clone();
                    let updater = async move {
                        while updater_ctx.status_kind().is_initializing() {
                            tokio::task::yield_now().await;
                        }
                        assert_eq!(updater_ctx.status_kind(), ActorStatusKind::Normal);

                        updater_ctx
                            .send_to(test_addr, UpdateConfig::new(AnyConfig::default()))
                            .await
                            .expect("failed to start test group");
                        updater_ctx
                            .send_to(
                                init_addr,
                                UpdateConfig::new(config(SEND_CLOSING_AFTER.as_secs())),
                            )
                            .await
                            .expect("failed to update init config");

                        updater_ctx
                            .try_send_to(
                                updater_ctx.addr(),
                                TerminateSystem(TerminateReason::Signal(SignalKind::UnixTerminate)),
                            )
                            .expect("failed to send terminate message");
                    };
                    let advance_time = async {
                        rx.recv().await.expect("missing polite Terminate");
                        sleep(&mock, SEND_CLOSING_AFTER).await;

                        let closed_at = rx.recv().await.expect("mailbox was not closed");
                        let remaining = STOP_GROUP_AFTER - SEND_CLOSING_AFTER;
                        sleep(&mock, remaining).await;
                        closed_at
                    };
                    let (_, _, closed_at) =
                        tokio::join!(exec(ctx, topology), updater, advance_time);
                    closed_at
                })
            }),
        )
        .await
        .expect("updated termination timeouts were not applied")
        .expect("cannot start");

        assert_eq!(closed_at.duration_since(started_at), SEND_CLOSING_AFTER);
        assert_eq!(started_at.elapsed(), STOP_GROUP_AFTER);
    }

    #[tokio::test]
    async fn terminate() {
        let (tx, mut rx) = mpsc::unbounded_channel();

        let group = ActorGroup::new()
            .termination_policy(TerminationPolicy::manually())
            .exec(move |mut ctx| {
                let tx = tx.clone();
                async move {
                    while let Some(envelope) = ctx.recv().await {
                        msg!(match envelope {
                            msg @ Terminate => {
                                let _ = tx.send(msg.reason);
                                break;
                            }
                            _ => {}
                        });
                    }
                }
            });

        let topology = Topology::empty();
        let test_terminate = topology.local("test.terminate");
        test_terminate.mount(group);

        do_start(topology, false, |ctx, topology| async move {
            ctx.try_send_to(
                ctx.addr(),
                TerminateSystem(TerminateReason::Signal(SignalKind::UnixTerminate)),
            )
            .expect("failed to send terminate message");
            for group in topology.locals() {
                ctx.send_to(group.addr, UpdateConfig::new(AnyConfig::default()))
                    .await
                    .expect("failed to send update config message");
            }
            exec(ctx, topology).await;
        })
        .await
        .expect("cannot start");

        let reason = rx.recv().await.expect("failed to receive terminate reason");
        assert_eq!(reason, TerminateReason::Signal(SignalKind::UnixTerminate));
    }
}
