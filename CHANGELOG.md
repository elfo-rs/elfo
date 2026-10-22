# Changelog
All notable changes to this project will be documented in this file.

The format is based on [Keep a Changelog](https://keepachangelog.com/en/1.0.0/),
and this project adheres to [Semantic Versioning](https://semver.org/spec/v2.0.0.html).

<!-- next-header -->

## [Unreleased] - ReleaseDate

### Added
- core/context: add `resolve().with_sender()` to get the responder address along with the response ([#194]).

### Changed

- **BREAKING** core/context: dropping a request envelope received from the context without unpacking it yields `RequestError::Ignored` instead of `Failed` ([#194]).
- **BREAKING** core/message: remove `Message::labels()` and the `_priv::metrics` reexport ([#191]).
- core/context: use static keys for message metrics ([#191]).
- telemeter: cache actor telemetry keys in the scope ([#191]).
- logger: use static keys for event counters ([#191]).

### Fixed
- network: complete requests when response decoding fails ([#193]).
- core/request: prevent late responses from replacing the successful result of an any-request ([#192]).
- core/config: hide `AnyConfig` contents in message dumps ([#190]).
- core/config: hide secret values in `Secret<T>` deserialization errors ([#190]).
- configurer: hide source text in TOML parse errors ([#190]).

[#193]: https://github.com/elfo-rs/elfo/pull/193
[#192]: https://github.com/elfo-rs/elfo/pull/192
[#190]: https://github.com/elfo-rs/elfo/pull/190
[#191]: https://github.com/elfo-rs/elfo/pull/191
[#194]: https://github.com/elfo-rs/elfo/pull/194

## [0.2.0-alpha.21] - 2026-03-27
### Added
- network: add the `turmoil` v0.7 transport (the `turmoil07` feature).
- core: integration with `tokio-console` if the `tokio_unstable` cfg and `tokio-tracing` feature are enabled. See actoromicon for details ([#173]).
- core/task: expose unstable `task::spawn_blocking` and `task::Builder` ([#173]).

### Changed
- logger: move `EnvFilter` under the `env-filter` feature (enabled by default) ([#173]).

### Fixed
- telemeter: set correct content-type to support latest Prometheus versions ([#181]).

[#181]: https://github.com/elfo-rs/elfo/issues/181
[#173]: https://github.com/elfo-rs/elfo/pull/173

### Changed
- **BREAKING** core/context: make `unbounded_send`/`unbounded_send_to` to first try to take a permit from the semaphore, thus unbounded sends will affect other senders.

## [0.2.0-alpha.20] - 2025-09-11
### Added
- test/proxy: add fallible methods for requesting ([#162]).
- test/proxy: add the `Proxy::node_launch_id()` method.
- logger: add the `format.colorization` parameter to force colors in logs.
- network: emit the `elfo_network_io_write_waiting_seconds` metric.
- network: emit the `elfo_message_waiting_time_seconds` metric for all messages.
- network: emit TCP-specific metrics if configured ([#170]).
- core/messages: add `Terminate::reason` ([#167]).
- core/source: add `SourceHandle::terminate_by_ref()`.

### Changed
- **BREAKING** core/source: now `SourceHandle::terminate()` returns a boolean.
- network: revise connection management ([#163]).
- network: abort connections on reconfiguration if related address is removed from the config.
- core: make `NodeLaunchId` based on `NonZeroU64`.

### Fixed
- network: decrease the `elfo_network_rx_flows` metric only in network actors.
- network: don't limit the size of LZ4 frames implicitly.
- network: fix `Display` instance for `Transport` ([#168]).
- core/topology: `Topology::locals()` excludes non-mounted groups ([#164]).
- core: enabling the `unstable` feature doesn't enable `elfo-telemeter` ([#169]).
- telemeter: explicitly specify a dependency on `tokio/net` ([#169]).

[#162]: https://github.com/elfo-rs/elfo/pull/162
[#163]: https://github.com/elfo-rs/elfo/pull/163
[#164]: https://github.com/elfo-rs/elfo/pull/164
[#167]: https://github.com/elfo-rs/elfo/pull/167
[#168]: https://github.com/elfo-rs/elfo/pull/168
[#169]: https://github.com/elfo-rs/elfo/pull/169
[#170]: https://github.com/elfo-rs/elfo/pull/170

## [0.2.0-alpha.19] - 2025-05-21
### Added
- core/message: add `AnyMessage::downcast_mut()` ([#159]).

[#159]: https://github.com/elfo-rs/elfo/pull/159

## [0.2.0-alpha.18] - 2025-03-14
### Added
- configurer: add a test constructor for `ReloadConfigsRejected` ([#151]).
- network: more flexible way to control compression ([#150]).
- dumper: support `{time:<FORMAT>}` in the `path` parameter ([#145]).
- core/actor: allow construction of arbitrary `ActorStatusKind` in tests ([#148]).
- core/errors: make errors cloneable ([#156]).

### Changed
- **BREAKING** network/config: revise compression settings ([#150]).

### Fixed
- core/addr: probabilistic panics if `NodeNo` is generated ([#144]).
- test/proxy: remove lifetime from `request(_to)` futures ([#146]).
- macros/message: avoid `Debug::fmt()` ambiguous ([#147]).
- network: prevent recursion if a response token cannot be sent when a peer is gone ([#149]).
- network/discovery: avoid extra delays if multiple data connections are failed ([#152]).
- network/discovery: reconnect failed connections in more cases.

[#144]: https://github.com/elfo-rs/elfo/issues/144
[#145]: https://github.com/elfo-rs/elfo/pull/145
[#146]: https://github.com/elfo-rs/elfo/pull/146
[#147]: https://github.com/elfo-rs/elfo/pull/147
[#148]: https://github.com/elfo-rs/elfo/pull/148
[#149]: https://github.com/elfo-rs/elfo/pull/149
[#150]: https://github.com/elfo-rs/elfo/pull/150
[#151]: https://github.com/elfo-rs/elfo/pull/151
[#152]: https://github.com/elfo-rs/elfo/pull/152
[#156]: https://github.com/elfo-rs/elfo/pull/156

## [0.2.0-alpha.17] - 2024-12-01
### Added
- core/topology: add `Topology::set_node_no()` and `Topology::node_no()`.
- core/envelope: add `Envelope::request_id()`.
- core/config: impl `FromStr` for `Secret` ([#135]).
- core/init: emit the `elfo_start_time_seconds` metric.
- core/actor: implement `Display` for `ActorMeta` ([#74]).
- network: add `idle_timeout` to detect and disconnect stuck connections ([#137]).
- network: add the `turmoil` transport for testing distributed actors ([#137]).

### Changed
- **BREAKING** core/node: remove `node` module, `NodeNo` is moved to `addr`.
- logger: use `/` as a delimiter between an actor's group and key ([#74]).
- core/addr: expose the `addr` module.
- core: generate `NodeNo` randomly if not provided.
- network: don't force `safe-*` features of the `lz4_flex` crate ([#136]).
- configurer: send `UpdateConfig` unboundedly.

### Fixed
- core: update the `idr-ebr` crate to v0.3 to fix possible crash in `Context::finished()`.
- logger: replace the `atty` crate with `IsTerminal` to fix cargo-audit warnings.
- macros/msg: better go-to-definition via RA ([#141]).
- macros/message: irregular warnings about `non_snake_case` by RA.
- configurer: apply own configuration on the fly.

[#74]: https://github.com/elfo-rs/elfo/issues/74
[#135]: https://github.com/elfo-rs/elfo/pull/135
[#136]: https://github.com/elfo-rs/elfo/pull/136
[#137]: https://github.com/elfo-rs/elfo/pull/137
[#141]: https://github.com/elfo-rs/elfo/issues/141

## [0.2.0-alpha.16] - 2024-07-24
### Added
- core: `Context::status_kind` API, now actors can read `ActorStatusKind` from the context ([#133]).
- core: `is_*` methods on `ActorStatusKind` for each variant ([#133]).
- Specify MSRV as 1.76.
- logger: log truncation up to the `max_line_size` configuration parameter ([#128]).
- core: directly accept never returning functions in `ActorGroup::exec()` ([#127]).
- core/context: add `Context::unbounded_send(_to)` methods.
- errors: add `From<SendError> for TrySendError` and `SendError::{into_inner,map}` methods.
- core/config: add the `system.mailbox.capacity` parameter to set the mailbox capacity.
- core/context: add `Context::set_mailbox_capacity()`.
- docs: expose all configs to the rustdoc.

### Changed
- **BREAKING** core/mailbox: default capacity is `100` now.
- **BREAKING** macros: remove the `network` feature ([#127]).
- **BREAKING** core/message: remove `AnyMessage::upcast()` in favor of `AnyMessage::new()` ([#127]).
- **BREAKING** core/envelope: `Envelope::message()` returns `AnyMessageRef` ([#127]).
- core/mailbox: move to an intrusive MPSC queue greatly improving performance ([#52]).
- core/message: allow `AnyMessage` to be downcasted to `AnyMessage` ([#127]).
- core/message: stabilize `AnyMessage` and `AnyMessageRef` ([#127]).
- core/message: faster `AnyMessage` serialization ([#127]).
- tracing: improve performance of `TraceId::generate()`.
- dumping: remove unstable `Timestamp`.

### Fixed
- core/request: avoid all-request to multiple groups hanging in some cases ([#127]).
- core/config: catch panics during deserialization of user configs.

[#52]: https://github.com/elfo-rs/elfo/issues/52
[#127]: https://github.com/elfo-rs/elfo/pull/127
[#128]: https://github.com/elfo-rs/elfo/pull/128
[#133]: https://github.com/elfo-rs/elfo/pull/133

## [0.2.0-alpha.15] - 2024-05-13
### Added
- coop: expose `coop::consume_budget()` to call in long computations. See documentation of the `coop` module for details.
- coop: prefer a time-based budgeting if the telemetry is enabled ([#13]).
- proxy: add `Proxy::try_send_to()` and `Proxy::request_to()`.
- telemeter: support gzip.
- telemeter/openmetrics: expose units of registered metrics.
- telemeter: the `elfo_metrics_storage_shards` gauge metric.

### Changed
- core: replace sharded-slab with idr-ebr to reduce contention on messaging.
- macros/msg: replace a chain of `is()` with type id to improve codegen.
- telemeter: a new sharded-by-threads storage, it increases perf and dramatically reduces contention.
- telemeter: revise default DDSketch parameters. It improves stability for some cases.
- telemeter: rename the `Prometheus` sink to `OpenMetrics` with aliasing.
- telemeter: make preemption points to the merge process.

### Fixed
- core/init: stuck on startup if a config's deserialization fails ([#125]).
- telemetry: now `elfo_message_handling_time_seconds` doesn't include the time of task switching if an actor is preempted due to elfo's budget system.
- telemetry: don't produce allocator metrics if not enabled.
- telemeter: validate quantiles (0.0..=1.0) in the config.
- core: get rid of a dirty hack preventing high CPU usage in case of the large number of responses ([#41]).

[#13]: https://github.com/elfo-rs/elfo/issues/13
[#41]: https://github.com/elfo-rs/elfo/issues/41
[#125]: https://github.com/elfo-rs/elfo/issues/125

## [0.2.0-alpha.14] - 2024-02-27
### Fixed
- test: `unstable` features ([#124]).
- macros/msg: allow unknown lints to avoid warnings on clippy before 0.1.76.

[#124]: https://github.com/elfo-rs/elfo/pull/124

## [0.2.0-alpha.13] - 2024-02-26
### Added
- test: `extract_message` and `extract_request` helpers ([#121]).
- test: unstable `proxy_with_route()` ([#123]).

### Changed
- core: changed OOM prevention trigger (that gracefully shutdowns the service) from old `used > total * ratio` to new `avail < total * (1 - ratio)` ([#120]).

### Fixed
- macros/msg: clippy `blocks_in_conditions` warnings.

[#120]: https://github.com/elfo-rs/elfo/pull/120
[#121]: https://github.com/elfo-rs/elfo/pull/121
[#123]: https://github.com/elfo-rs/elfo/pull/123

## [0.2.0-alpha.12] - 2023-12-21
### Changed
- **BREAKING** restarting: the default restart policy is `RestartPolicy::never()` now ([#118]).
- restarting: linear backoff is replaced with exponential backoff ([#118]).
- restarting: the restart policy can be overridden through configuration ([#118]).
- deps: update `quanta` to v0.12, `hyper` to v1 and `erased-serde` to v0.4.
- context: slightly improve performance of time measurements.
- utils: slightly improve performance of `RateLimiter`.
- telemeter: handle only `GET /metrics` requests.
- telemeter: rename the `address` config parameter to `listen` with alias to the old name.
- context: added `Context::start_info` to retrieve information related to the start of the actor ([#118]).

[#118]: https://github.com/elfo-rs/elfo/pull/118

### Fixed
- telemeter: avoid spawning tasks for a HTTP server, it improves common metrics.

## [0.2.0-alpha.11] - 2023-11-10
### Added
- network: DNS resolve for TCP transport.

### Fixed
- network: unrouted requests don't lead to infinite waiting anymore ([#116]).
- network: release routed if flow closed.
- network: reconnect a control connection in the case of one-way discovery.
- core: use the right slot's key to remove actors.

[#116]: https://github.com/elfo-rs/elfo/pull/116

## [0.2.0-alpha.10] - 2023-10-11
### Added
- core: unstable `ActorGroup::stop_order()` to specify termination order.
- network: support UDS (configured as `uds://path/to/socket`).
- network: reconnect on failures.

### Changed
- core: improve uniqueness of `Addr` between node restarts.
- network: add connect, bind and handshake timeouts.
- network: concurrent connection establishing on listening nodes.

### Fixed
- network: avoid sending repetitive `CloseFlow`.
- network: increase the window of routed flow if messages are lost.
- network: flow control bug in case of an unstable actor.
- configurer: avoid race condition with configs on startup ([#109]).
- core: forget tokens in duplicated envelopes ([#110]).
- core: check an address on slab accesses.
- telemeter: restart on error ([#112]).

[#109]: https://github.com/elfo-rs/elfo/pull/109
[#110]: https://github.com/elfo-rs/elfo/pull/110
[#112]: https://github.com/elfo-rs/elfo/pull/112

## [0.2.0-alpha.8] - 2023-08-25
### Added
- message: support deserialization of AnyMessage ([#107]).

[#107]: https://github.com/elfo-rs/elfo/pull/107

### Fixed
- logger: `tracing-log` events are now properly filtered by target when `tracing-log` feature is enabled ([#106]).

[#106]: https://github.com/elfo-rs/elfo/pull/106

## [0.2.0-alpha.7] - 2023-08-11
### Fixed
- supervisor: deadlock if a router returns `Outcome::Multicast` ([#105]).
- supervisor: print the system config, not only the custom one.

[#105]: https://github.com/elfo-rs/elfo/pull/105

## [0.2.0-alpha.6] - 2023-08-04
### Added
- network: initial implementation of distribution.
- macros: support `#[message(protocol = "X")]`.
- macros: add `set_protocol!`.
- messages: `SubscribeToActorStatuses::forcing()`.

### Changed
- **BREAKING** errors: replace `RequestError::Closed(envelope)` with `Failed`.
- **BREAKING** message: check uniqueness of (protocol, name) pair.
- message: now `AnyMessage` implements `Message`, but it's still hidden.
- message: add `Message::{name,protocol,labels,upcast}`.
- macros: improve error reporting.

### Fixed
- request: now `RequestError::Ignored` can be returned only if the envelope is received.
- macros: allow generic requests in `msg!`: `msg!(match e { (R, token) => .. })`.
- network: notify the request sender on response decoding error ([#102]).

[#102]: https://github.com/elfo-rs/elfo/pull/102

## [0.2.0-alpha.4] - 2023-07-06
### Fixed
- configurer: fix data race with empty mailbox ([#97])

[#97]: https://github.com/elfo-rs/elfo/pull/97

## [0.2.0-alpha.3] - 2023-07-05
### Added
- context: add `Context::set_restart_policy` to override a group's default restart policy ([#48]).

### Changed
- **BREAKING** group: make the module private, reexport `TerminationPolicy` and `RestartPolicy` ([#48]).
- **BREAKING** core: `start` and `try_start` functions are moved to `elfo::init` module ([#95]).

### Added
- init,configurer: allow to check configs without starting the system ([#95]).

[#95]: https://github.com/elfo-rs/elfo/pull/95
[#48]: https://github.com/elfo-rs/elfo/issues/48

## [0.2.0-alpha.2] - 2023-06-14
### Added
- logger: add `targets` section to the config ([#92]).

### Changed
- **BREAKING** remove `system.logging.targets` section ([#92]).

[#92]: https://github.com/elfo-rs/elfo/pull/92

## [0.2.0-alpha.1] - 2023-06-01
### Changed
- **BREAKING** supervisor: actors discard `ValidateConfig` by default ([#49], [#87]).
- **BREAKING** configurer: rename `AnyConfig::new` into `AnyConfig::from_value` and mark it unstable ([#90]).
- configurer: send `UpdateConfig` as a regular message instead of a request ([#49], [#90]).

### Fixed
- mailbox: avoid data race between `Mailbox::close()` and `Mailbox::recv()` methods ([#89]).

[#90]: https://github.com/elfo-rs/elfo/pull/90
[#89]: https://github.com/elfo-rs/elfo/pull/89
[#87]: https://github.com/elfo-rs/elfo/pull/87
[#49]: https://github.com/elfo-rs/elfo/issues/49

## [0.2.0-alpha.0] - 2023-05-16
### Added
- messages: `Impossible` that cannot be constructed ([#39]).

### Changed
- **BREAKING** all built-in actors are moved to the `batteries` module.
- **BREAKING** source: move to dynamic sources, see the Actoromicon for details ([#50]).
- **BREAKING** context: make `Context::try_recv()` async, now it polls sources and respects an actor's budget ([#24], [#70]).
- **BREAKING** proxy: make `Proxy::try_recv()` async.
- **BREAKING** rename `Schema` to `Blueprint`.
- **BREAKING** mark public system messages as "non_exhaustive" ([#35]).
- **BREAKING** stream: rename `Yielder` to `Emitter`.
- source: new sources are fair ([#58]).
- status: `Alarming` is logged with `Warn` level instead of `Error`.
- deps: update `syn` to v2, `sealed` to v0.5, `quanta` to v0.11.
- context: speedup `Context::recv()` up to 10%.
- context: now `Context::(try_)send(_to)()` can be used with requests for "fire and forget" style ([#15]).

### Fixed
- init: ignore the first signal after OOM is prevented.

### Removed
- **BREAKING** proxy: `non_exhaustive()`, it's hard to make it work with async `try_recv()`.
- **BREAKING** configurer: remove `TryReloadConfigs`, use `ReloadConfigs` instead.
- **BREAKING** time: remove `Stopwatch` in favor of `Delay`.
- Deprecated stuff: `tls`, `Proxy::set_addr()`, `RequestBuilder::from()`, `Scope::addr()`, also `actors` and `trace_id` modules.

[#70]: https://github.com/elfo-rs/elfo/issues/70
[#58]: https://github.com/elfo-rs/elfo/issues/58
[#50]: https://github.com/elfo-rs/elfo/issues/50
[#39]: https://github.com/elfo-rs/elfo/issues/39
[#35]: https://github.com/elfo-rs/elfo/issues/35
[#24]: https://github.com/elfo-rs/elfo/issues/24
[#15]: https://github.com/elfo-rs/elfo/issues/15

## [0.1.40] - 2023-03-07
### Added
- dumper: add `Truncate` mode ([#85]).
- dumper: add `rules` section to the config ([#85]).
- dumper: add `log_cooldown` parameter ([#85]).
- utils: add `likely()` and `unlikely()` hints ([#85]).
- scope: add `with_serde_mode` ([#85]).

### Changed
- move to 2021 edition and v2 resolver ([#42]).
- configurer: update the `toml` crate to v0.7.
- dumper: rename the `interval` parameter to `write_interval` ([#85]).

### Fixed
- message: use smallbox right way, speedup messaging.
- dumper: handle overflow right way ([#83]).

[#85]: https://github.com/elfo-rs/elfo/pull/85
[#83]: https://github.com/elfo-rs/elfo/issues/83
[#42]: https://github.com/elfo-rs/elfo/issues/42

## [0.1.39] - 2022-11-22
### Added
- stuck_detection: a basic detector under the `unstable-stuck-detection` feature.
- source: `impl Source for Option<impl Source>` ([#82]).

### Fixed
- pinger: avoid getting stuck during reconfiguration.

[#82]: https://github.com/elfo-rs/elfo/pull/82

## [0.1.38] - 2022-09-09
### Added
- proxy: add `set_recv_timeout` method ([#76]).
- utils: add `RateLimiter::reset` method.
- telemetry: `per_actor_key` now can be a pair `(regex, template)`.

### Changed
- proxy: replace busy loop in recv with timer ([#76], [#77]).
- utils: now period in `RateLimiter` is configurable.

### Fixed
- proxy: add the location of a caller to panics ([#75]).
- telemeter: make `elfo_metrics_usage_bytes` more accurate.
- context: decrement a budget only when an envelope has been actually received.
- configurer: check up-to-date on SIGHUP right way.
- scope: calculate allocations of cloned scopes ([#79]).

[#79]: https://github.com/elfo-rs/elfo/pull/79
[#77]: https://github.com/elfo-rs/elfo/pull/77
[#76]: https://github.com/elfo-rs/elfo/pull/76
[#75]: https://github.com/elfo-rs/elfo/issues/75

## [0.1.37] - 2022-06-03
### Added
- context: now `elfo_message_handling_time_seconds` includes pseudo messages `<Startup>` and `<EmptyMailbox>` ([#64]).
- routers: add `Outcome::GentleUnicast` and `Outcome::GentleMulticast` ([#65]).
- telemeter: support "global" metrics, produced outside the actor system ([#43], [#55]).

### Changed
- context: reduce the budget of `recv()` from `256` to `64`.

### Fixed
- mailbox: drop all messages in a mailbox once an actor terminates ([#68]).
- core: `ValidateConfig`, `Terminate` and `Ping` doesn't cause spawning singletons ([#63]).
- macros: make it possible to use `#[message]` inside functions ([#69]).

[#69]: https://github.com/elfo-rs/elfo/issues/69
[#68]: https://github.com/elfo-rs/elfo/issues/68
[#65]: https://github.com/elfo-rs/elfo/issues/65
[#64]: https://github.com/elfo-rs/elfo/issues/64
[#63]: https://github.com/elfo-rs/elfo/issues/63
[#55]: https://github.com/elfo-rs/elfo/issues/55
[#43]: https://github.com/elfo-rs/elfo/issues/43

## [0.1.36] - 2022-05-13
### Changed
- context: now `recv()` polls sources and the mailbox fairly ([#57]).

[#57]: https://github.com/elfo-rs/elfo/pull/57

## [0.1.35] - 2022-03-23
### Added
- topology: unstable support for multiple runtimes.
- dumping: support `#[message(dumping = "disabled")]`.
- context: run `task::yield_now()` after many `recv()` calls to prevent starving other actors.

### Changed
- message: use vtable directly instead of LTID.

## [0.1.34] - 2022-02-25
### Added
- dumping, dumper: add `thread_id` to dumps (as the `th` field).
- telemetry: produce `elfo_allocated_bytes_total` and `elfo_deallocated_bytes_total` metrics ([#3], [#4], [#5]).

[#5]: https://github.com/elfo-rs/elfo/pull/5
[#4]: https://github.com/elfo-rs/elfo/pull/4
[#3]: https://github.com/elfo-rs/elfo/pull/3

## [0.1.33] - 2022-02-07
### Added
- context: add `Context::try_send`.
- errors: add `TrySendError::map` and `RequestError::map`.
- dumping: write `ts` firstly to support the `sort` utility.
- dumping: support multiple dump classes.
- dumping: expose unstable API for external dumping.
- dumper: extract a dump's name if it's not specified.
- dumper: support the `{class}` variable in config's `path` param.
- dumper: don't dump large messages, configurable by `max_dump_size` param (64KiB by default).
- telemeter: add `Retention::ResetOnScrape` policy as the simplest way to protect against stabilization with time.
- scope: `try_set_trace_id`.

### Changed
- telemeter: use `Retention::ResetOnScrape` by default.

### Fixed
- dumper: don't dump partially invalid messages. Previously, it could lead to file corruption.
- Avoid rare `invalid LTID` errors.
- init: do not start termination if the memory tracker fails to read files.

## [0.1.32] - 2021-12-21
### Added
- stream: add `Stream::generate()` to generate a stream from a generator.
- init: check memory usage and terminate the system gracefully if the threshold is reached (`90%`).
- init: add the `elfo_memory_usage` metric.
- tracing: `TraceIdValidator` to check incoming raw trace ids.

### Changed
- init: rename to `system.init` and enable metrics for it.
- The `trace_id` module is deprecated in favor of `tracing`.

## [0.1.31] - 2021-12-09
### Added
- configurer: add the `TryReloadConfigs` request.
- configurer: warn if a group is updating a config suspiciously long time.
- pinger: an actor group that pings other groups to detect freezes.

### Changed
- context: `request(msg).from(addr)` is deprecated in favor of `request_to(addr, msg)`.
- Actors reuse a message's trace id when start instead of generating a new one.
- Actors reuse `Terminate`'s trace id after the mailbox is closed.
- supervisor: restart actors with a linear backoff, starting immediately and with 5s step.
- `Ping`s are handled automatically now.

### Fixed
- `ActorStatusReport`s are dumped after incoming messages.

## [0.1.30] - 2021-11-29
### Added
- `elfo_busy_time_seconds` metric.
- logging: add the `system.logging.targets` section to override logging options for specific targets.

### Changed
- logging: replace `max_rate` with `max_rate_per_level`.

## [0.1.29] - 2021-11-09
### Added
- `MoveOwnership` to transfer ownership over messaging.
- telemeter: `elfo_metrics_usage_bytes` metric.

### Changed
- telemeter: render new counters with `0` value during scraping to avoid [some problems](https://www.section.io/blog/beware-prometheus-counters-that-do-not-begin-at-zero/).

### Fixed
- context: sending methods return an error if a message is discarded by all recipients. Previously, such messages can sometimes be considered as delivered.
- telemeter: close the server before termination.

## [0.1.28] - 2021-10-14
### Added
- Expose `ActorMeta` and `ActorStatusKind`.
- Provide methods to inspect `ActorStatus`.
- `SubscribeToActorStatuses` and `ActorStatusReport` messages.

### Changed
- context: `Context::recv()` and `Context::try_recv()` panics if called again after returning `None`.
- logger: use `_location` and `_module` instead of `@location` and `@module`.
- logger: remove the cargo prefix from locations.
- telemeter: hide rendered metrics in dumps.
- dumping: responses are dumped with the `RequestName::Response` name.

### Fixed
- telemetry: emit metrics in `ctx.respond()`.

## [0.1.27] - 2021-09-27
### Fixed
- telemeter: remove duplicate actor_group/actor_key labels.

## [0.1.26] - 2021-09-27
### Added
- telemeter: periodically compact distributions between scrape requests.

### Fixed
- telemetry: preserve metrics per an actor key after respawning.
- dumper: update the config right way.

## [0.1.25] - 2021-09-24
### Fixed
- supervisor: remove an extra update of configs at startup.
- start: wait some time before exiting in case of errors at startup.

## [0.1.24] - 2021-09-23
### Added
- configurer: merge `[common]` section into all actor group's sections.

### Fixed
- A race condition that leads to `config is unset` at startup.
- telemetry: do not panic if used outside the actor system.

## [0.1.23] - 2021-09-20
### Added
- Graceful termination.
- logging: `elfo_emitted_events_total`, `elfo_limited_events_total` and `elfo_lost_events_total` metrics.
- logging: per group rate limiter, configurable via `system.logging.max_rate` (`1000` by default).
- dumping: per group rate limiter, configurable via `system.dumping.max_rate` (`100_000` by default).
- dumping: `elfo_emitted_dumps_total` and `elfo_limited_dumps_total` metrics.
- logger: `elfo_written_events_total` metric.
- configurer: reload configs forcibly on SIGUSR2.
- group: add the `restart_policy` method to specify a restarting behaviour.
- group: add the `termination_policy` method to specify a restarting behaviour.
- proxy: add `Proxy::finished()` to await termination and `Proxy::close()` to close a (sub)proxy's mailbox.
- dumping: add `dumping::hide()` to hide large fields.

### Fixed
- logger: a memory leak in case of a full channel.
- A new actor status: `Terminating`.

## [0.1.22] - 2021-09-13
### Fixed
- Set last versions of subcrates.

## [0.1.21] - 2021-09-13
### Added
- dumper: provide more detailed errors.

### Changed
- Replace the `elfo_inactive_actors_total` metric with more common `elfo_actor_status_changes_total` one.

## [0.1.20] - 2021-09-09
### Added
- telemeter: interoperability with the `metrics` crate.
- supervisor: `elfo_active_actors`, `elfo_inactive_actors_total`, `elfo_restarting_actors` metrics.
- context: `elfo_message_waiting_time_seconds`, `elfo_message_handling_time_seconds`, `elfo_sent_messages_total` metrics.
- dumping: `elfo_lost_dumps_total` metric.
- dumper: `elfo_written_dumps_total` metric.
- logger: add a filtering layer to control per group logging. Now it's possible to use `system.logging.max_level` under a group section in order to alter the filter settings.

### Fixed
- dumper: protect against serialization errors.

### Changed
- tls: deprecated in favor of `scope`.

## [0.1.19] - 2021-08-24
### Added
- signal: add `signal::Signal` in order to work with signals.
- configurer: reload configs on SIGHUP.
- logger: get spans back in order to enable filtering by `RUST_LOG`.
- logger: reopen a log file on SIGHUP and when the config is changed.
- logger: add `format.with_location` and `format.with_module` options to append `@location` and `@module` fields to logs.
- dumper: the dumping subsystem and an actor group to save messages on disk.
- `Message::NAME` and `Message::PROTOCOL`.

### Fixed
- `assert_msg!`: fix false positive `unreachable_patterns` warnings.
- `msg!`: fix lost `unreachable_patterns` warnings in some cases.
- `msg!`: support `A | B | C` where components aren't units right way.
- logger: support values containing `=`.

## [0.1.18] - 2021-06-23
### Changed
- Expose the `tls` module to work with the task-local storage.
- Mailboxes are now based on a growing queue instead of the fixed one.
- Increase the maximum size of mailboxes up to 100k messages.

## [0.1.17] - 2021-06-10
### Added
- `Proxy::sync()`: waits until the testable actor handles all previously sent messages.
- Expose `time::{pause, resume, advance}` under the `test-util` feature.
- `time::Stopwatch`.
- `message(transparent)`.

### Fixed
- Do not panic in case of late `resolve()` calls for `Any` requests.

## [0.1.16] - 2021-06-02
### Added
- docs: show features on docs.rs.

### Fixed
- Terminate/restart actors more accurately.

## [0.1.15] - 2021-05-31
### Fixed
- Requests that require only one response return the first _successful_ instead of the last one.

## [0.1.14] - 2021-05-27
## Added
- `Proxy::addr()`

## [0.1.12] - 2021-05-18
### Fixed
- Set last versions of subcrates.

## [0.1.11] - 2021-05-18
### Added
- logger: an actor group to log everything.
- Trace ID generation and propagation.
- `stream::Stream`: a wrapper to attach streams to a actor context.

### Changed
- configurer: update system configs before user ones.

## [0.1.10] - 2021-05-14
### Fixed
- `Proxy::subproxy`.

### Changed
- configurer: do not send `Ping`s.

## [0.1.9] - 2021-05-12
### Added
- configurer: nested config paths support ([#1]).
  E.g. local topology name `gates.web` corresponds to the following TOML section: `[gates.web]`.
- `Context::group()` to get a group's address.

[#1]: https://github.com/elfo-rs/elfo/pull/1

### Fixed
- `elfo::test::proxy`: a race condition at startup.

## [0.1.8] - 2021-05-06
### Added
- `Proxy::subproxy()`.

### Changed
- Deprecate `Proxy::set_addr()`.

## [0.1.7] - 2021-05-06
### Added
- `Proxy::set_addr()`.

## [0.1.6] - 2021-04-20
### Added
- `#[message]`: add the `part` attribute.

### Changed
- supervisor: log using a group's span.
- configurer: print a group name with errors.
- `assert_msg(_eq)!`: print unexpected messages.

## [0.1.5] - 2021-04-15
### Fixed
- Actually print error chains.

## [0.1.4] - 2021-04-15
### Fixed
- Print causes of `anyhow::Error`.

## [0.1.3] - 2021-04-08
### Added
- `msg!`: support `a @ A` pattern.

## [0.1.2] - 2021-04-08
### Added
- `msg!` matches against `enum`s.
- Add `Proxy::send_to()` to test subscriptions.

### Fixed
- Fix race condition at startup.
- Fix casts of panic messages.

### Changed
- Update startup mechanics.
- `Local<T>` implements `Debug` even if `T` doesn't.
- `msg!` accepts `A | B` patterns.

## [0.1.1] - 2021-04-03
### Added
- Add the "full" feature.

### Changed
- Move `configurer` to a separate crate.

## [0.1.0] - 2021-04-03
- Feuer Frei!

<!-- next-url -->
[Unreleased]: https://github.com/elfo-rs/elfo/compare/elfo-v0.2.0-alpha.21...HEAD
[0.2.0-alpha.21]: https://github.com/elfo-rs/elfo/compare/elfo-v0.2.0-alpha.20...elfo-v0.2.0-alpha.21
[0.2.0-alpha.20]: https://github.com/elfo-rs/elfo/compare/elfo-v0.2.0-alpha.19...elfo-v0.2.0-alpha.20
[0.2.0-alpha.19]: https://github.com/elfo-rs/elfo/compare/elfo-v0.2.0-alpha.18...elfo-v0.2.0-alpha.19
[0.2.0-alpha.18]: https://github.com/elfo-rs/elfo/compare/elfo-v0.2.0-alpha.17...elfo-v0.2.0-alpha.18
[0.2.0-alpha.17]: https://github.com/elfo-rs/elfo/compare/elfo-v0.2.0-alpha.16...elfo-v0.2.0-alpha.17
[0.2.0-alpha.16]: https://github.com/elfo-rs/elfo/compare/elfo-v0.2.0-alpha.15...elfo-v0.2.0-alpha.16
[0.2.0-alpha.15]: https://github.com/elfo-rs/elfo/compare/elfo-v0.2.0-alpha.14...elfo-v0.2.0-alpha.15
[0.2.0-alpha.14]: https://github.com/elfo-rs/elfo/compare/elfo-v0.2.0-alpha.13...elfo-v0.2.0-alpha.14
[0.2.0-alpha.13]: https://github.com/elfo-rs/elfo/compare/elfo-v0.2.0-alpha.12...elfo-v0.2.0-alpha.13
[0.2.0-alpha.12]: https://github.com/elfo-rs/elfo/compare/elfo-v0.2.0-alpha.11...elfo-v0.2.0-alpha.12
[0.2.0-alpha.11]: https://github.com/elfo-rs/elfo/compare/elfo-v0.2.0-alpha.10...elfo-v0.2.0-alpha.11
[0.2.0-alpha.10]: https://github.com/elfo-rs/elfo/compare/elfo-v0.2.0-alpha.8...elfo-v0.2.0-alpha.10
[0.2.0-alpha.8]: https://github.com/elfo-rs/elfo/compare/elfo-v0.2.0-alpha.7...elfo-v0.2.0-alpha.8
[0.2.0-alpha.7]: https://github.com/elfo-rs/elfo/compare/elfo-v0.2.0-alpha.6...elfo-v0.2.0-alpha.7
[0.2.0-alpha.6]: https://github.com/elfo-rs/elfo/compare/elfo-v0.2.0-alpha.4...elfo-v0.2.0-alpha.6
[0.2.0-alpha.4]: https://github.com/elfo-rs/elfo/compare/elfo-v0.2.0-alpha.3...elfo-v0.2.0-alpha.4
[0.2.0-alpha.3]: https://github.com/elfo-rs/elfo/compare/elfo-v0.2.0-alpha.2...elfo-v0.2.0-alpha.3
[0.2.0-alpha.2]: https://github.com/elfo-rs/elfo/compare/elfo-v0.2.0-alpha.1...elfo-v0.2.0-alpha.2
[0.2.0-alpha.1]: https://github.com/elfo-rs/elfo/compare/elfo-0.2.0-alpha.0...elfo-v0.2.0-alpha.1
[0.2.0-alpha.0]: https://github.com/elfo-rs/elfo/compare/elfo-0.1.39...elfo-0.2.0-alpha.0
[0.1.40]: https://github.com/elfo-rs/elfo/compare/elfo-0.1.39...elfo-0.1.40
[0.1.39]: https://github.com/elfo-rs/elfo/compare/elfo-0.1.38...elfo-0.1.39
[0.1.38]: https://github.com/elfo-rs/elfo/compare/elfo-0.1.37...elfo-0.1.38
[0.1.37]: https://github.com/elfo-rs/elfo/compare/elfo-0.1.36...elfo-0.1.37
[0.1.36]: https://github.com/elfo-rs/elfo/compare/elfo-0.1.35...elfo-0.1.36
[0.1.35]: https://github.com/elfo-rs/elfo/compare/elfo-0.1.34...elfo-0.1.35
[0.1.34]: https://github.com/elfo-rs/elfo/compare/elfo-0.1.33...elfo-0.1.34
[0.1.33]: https://github.com/elfo-rs/elfo/compare/elfo-0.1.32...elfo-0.1.33
[0.1.32]: https://github.com/elfo-rs/elfo/compare/elfo-0.1.31...elfo-0.1.32
[0.1.31]: https://github.com/elfo-rs/elfo/compare/elfo-0.1.30...elfo-0.1.31
[0.1.30]: https://github.com/elfo-rs/elfo/compare/elfo-0.1.29...elfo-0.1.30
[0.1.29]: https://github.com/elfo-rs/elfo/compare/elfo-0.1.28...elfo-0.1.29
[0.1.28]: https://github.com/elfo-rs/elfo/compare/elfo-0.1.27...elfo-0.1.28
[0.1.27]: https://github.com/elfo-rs/elfo/compare/elfo-0.1.26...elfo-0.1.27
[0.1.26]: https://github.com/elfo-rs/elfo/compare/elfo-0.1.25...elfo-0.1.26
[0.1.25]: https://github.com/elfo-rs/elfo/compare/elfo-0.1.24...elfo-0.1.25
[0.1.24]: https://github.com/elfo-rs/elfo/compare/elfo-0.1.23...elfo-0.1.24
[0.1.23]: https://github.com/elfo-rs/elfo/compare/elfo-0.1.22...elfo-0.1.23
[0.1.22]: https://github.com/elfo-rs/elfo/compare/elfo-0.1.21...elfo-0.1.22
[0.1.21]: https://github.com/elfo-rs/elfo/compare/elfo-0.1.20...elfo-0.1.21
[0.1.20]: https://github.com/elfo-rs/elfo/compare/elfo-0.1.19...elfo-0.1.20
[0.1.19]: https://github.com/elfo-rs/elfo/compare/elfo-0.1.18...elfo-0.1.19
[0.1.18]: https://github.com/elfo-rs/elfo/compare/elfo-0.1.17...elfo-0.1.18
[0.1.17]: https://github.com/elfo-rs/elfo/compare/elfo-0.1.16...elfo-0.1.17
[0.1.16]: https://github.com/elfo-rs/elfo/compare/elfo-0.1.15...elfo-0.1.16
[0.1.15]: https://github.com/elfo-rs/elfo/compare/elfo-0.1.14...elfo-0.1.15
[0.1.14]: https://github.com/elfo-rs/elfo/compare/elfo-0.1.12...elfo-0.1.14
[0.1.12]: https://github.com/elfo-rs/elfo/compare/elfo-0.1.11...elfo-0.1.12
[0.1.11]: https://github.com/elfo-rs/elfo/compare/elfo-0.1.10...elfo-0.1.11
[0.1.10]: https://github.com/elfo-rs/elfo/compare/elfo-0.1.9...elfo-0.1.10
[0.1.9]: https://github.com/elfo-rs/elfo/compare/elfo-0.1.8...elfo-0.1.9
[0.1.8]: https://github.com/elfo-rs/elfo/compare/elfo-0.1.7...elfo-0.1.8
[0.1.7]: https://github.com/elfo-rs/elfo/compare/elfo-0.1.6...elfo-0.1.7
[0.1.6]: https://github.com/elfo-rs/elfo/compare/elfo-0.1.5...elfo-0.1.6
[0.1.5]: https://github.com/elfo-rs/elfo/compare/elfo-0.1.4...elfo-0.1.5
[0.1.4]: https://github.com/elfo-rs/elfo/compare/elfo-0.1.3...elfo-0.1.4
[0.1.3]: https://github.com/elfo-rs/elfo/compare/elfo-0.1.2...elfo-0.1.3
[0.1.2]: https://github.com/elfo-rs/elfo/compare/elfo-0.1.1...elfo-0.1.2
[0.1.1]: https://github.com/elfo-rs/elfo/compare/elfo-0.1.0...elfo-0.1.1
[0.1.0]: https://github.com/elfo-rs/elfo/releases/tag/elfo-0.1.0
