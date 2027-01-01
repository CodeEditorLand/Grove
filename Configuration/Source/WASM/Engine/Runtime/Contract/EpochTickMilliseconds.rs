//! # WASM::Engine::Runtime::Contract::EpochTickMilliseconds: ticker granularity
//!
//! ## Contract
//!
//! - `Const`: 100 ms, the wall-clock granularity of the epoch ticker that
//!   drives Wasmtime's epoch-interruption deadline.
//!
//! ## Limits
//!
//! - Bounds epoch granularity to 100 ms.

/// Wall-clock granularity, in milliseconds, of the epoch ticker that drives
/// Wasmtime's epoch-interruption deadline. The configured
/// `max_execution_time_ms` is converted into a count of these ticks. This is a
/// mechanism parameter (the resolution of the bound), not a limit default.
pub(in crate::WASM::Engine::Runtime) const Const: u64 = 100;
