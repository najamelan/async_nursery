# async_nursery - CHANGELOG

## [0.8.0] - 2026-12-22

  [0.8.0]: https://github.com/najamelan/async_nursery/compare/0.7.0...0.8.0

### Updated
  - **BREAKING**: Updated _async_executors_ to 0.9. When a task panics on `TokioCt` or `TokioTp`, awaiting the
    `NurseryStream` now resumes the panic with its original payload, like on the other executors. Before, it
    panicked with a new message.

### Fixed
  - README: when a task panics on _async-std_, the worker thread doesn't unwind, the executor keeps running.

## [0.7.0] - 2026-12-17

  [0.7.0]: https://github.com/najamelan/async_nursery/compare/0.6.0...0.7.0

### Updated
  - **BREAKING**: Updated _async_executors_ to 0.8.
  - **BREAKING**: `NurseErr` is `#[non_exhaustive]`, so new errors can be added without a breaking change.
  - Rust edition 2024. This requires Rust 1.85.

### Fixed
  - **BREAKING**: closing a `Nursery` as a `Sink` (eg. at the end of `SinkExt::forward`) closed the nursery for
    all its clones, while the docs said it did nothing. Now it disconnects only that clone, like dropping it.
    Use `close_nursery` to stop all clones.
  - `Nursery` and `NurseryStream` implement `Debug` even when the output type doesn't. `Nursery` is `Unpin`
    whatever the executor.
  - The `tracing` feature without `implementation` no longer pulls in _async_executors_, which it doesn't use
    in that case.
  - README: the features are documented (it said there are none), panics propagate to the task awaiting the
    `NurseryStream` on every executor, typos. The wasm example works with the current wasm-bindgen.

## [0.6.0] - 2025-01-12

  [0.6.0]: https://github.com/najamelan/async_nursery/compare/0.5.0...0.6.0
  
### Updated
  - **BREAKING**: Updated _async_executors_ to 0.7. Note that TokioCt now throws
    an error that is not `Send`.

## [0.5.0] - 2022-05-11

  [0.5.0]: https://github.com/najamelan/async_nursery/compare/0.4.1...0.5.0
  
### Updated
  - **BREAKING**: Updated _async_executors_ to 0.6.

## [0.4.1] - 2022-05-11

  [0.4.1]: https://github.com/najamelan/async_nursery/compare/0.4.0...0.4.1
  
### Fixed
  - Properly require features on our dependencies when we dont have all features enabled.

## [0.4.0] - 2022-01-06

  [0.4.0]: https://github.com/najamelan/async_nursery/compare/0.3.1...0.4.0
  
### Added
  - a default feature "implementation" that allows to get only the traits when
    depending with `default-features: false`. This will shed some dependencies.
  - Forward all new traits from async_executors on the `Nursery`, so now 
    `Timer`, `TokioIo`, `SpawnBlocking` and `YieldNow` are now available on
    the `Nursery` and the tracing wrappers when the wrapped executor provides those.
    Note that blocking tasks spawned with `SpawnBlocking` are not managed by
    the nursery. In any case they can't be interrupted once they start running.

### Updated
  - **BREAKING**: Updated _async_executors_ to 0.5.

## [0.3.1] - 2021-06-11

  [0.3.1]: https://github.com/najamelan/async_nursery/compare/0.3.0...0.3.1

### Fixed
  - Remove external_doc for rustdoc 1.54
  - Move CI to github


## [0.3.0] - 2021-01-01

[0.3.0]: https://github.com/najamelan/async_nursery/compare/0.3.0-beta.1...0.3.0

### Updated
  - **BREAKING CHANGE**: Update _async_nursery_ to 0.4.0 (supports tokio 1.0).

## [0.3.0-beta.1] - 2020-11-01

[0.3.0-beta.1]: https://github.com/najamelan/async_nursery/compare/0.2.0...0.3.0-beta.1

### Updated
  - **BREAKING CHANGE**: Update _async_nursery_ to 0.4.0-beta.1. Will drop beta when tokio releases 1.0

### Added
  - add proper support for tracing `Instrument` and `WithDispatch`.

### Fixed
  - remove thiserror dependency.

## [0.2.0] - 2020-06-24

[0.2.0]: https://github.com/najamelan/async_nursery/compare/0.1.0...0.2.0

### Updated
  - Update _async_nursery_ to 0.3.

## 0.1.0 - 2020-04-30

  - Initial release.




