//! # WASM::Engine::Runtime::Contract::FuelUnitsPerMillisecond: fuel policy rate
//!
//! ## Contract
//!
//! - `Const: u64 = 10_000_000`: the policy number of wasmtime fuel units
//!   granted per millisecond of `max_execution_time_ms`.
//!
//! ## Limits
//!
//! - Not a wall-clock equivalence. A wasmtime fuel unit is a deterministic
//!   instruction-count unit: most WebAssembly instructions consume 1 unit,
//!   `nop`/`drop`/`block`/`loop` consume 0, and operators whose work depends on
//!   a runtime operand may charge per byte, element or page. Fuel cannot be
//!   converted to nanoseconds; the epoch deadline is the wall-clock bound.
//! - The rate is an upper-bound calibration: a guest sustaining at most `10^10`
//!   fuel units per second exhausts the wall-clock epoch budget first, so fuel
//!   does not cut a configured budget short. A guest sustaining more than that
//!   hits the deterministic fuel bound earlier. When the epoch ticker is
//!   unavailable (no tokio runtime) fuel is the only bound and this rate is a
//!   loose, not exact, time estimate.

/// Fuel units granted per millisecond of the configured execution budget.
///
/// Wasmtime charges one unit per executed WebAssembly instruction (with a few
/// zero-cost structural operators and variable per-byte/per-element costs), so
/// this is an instruction-budget rate, not a nanoseconds conversion.
pub(in crate::WASM::Engine::Runtime) const Const: u64 = 10_000_000;
