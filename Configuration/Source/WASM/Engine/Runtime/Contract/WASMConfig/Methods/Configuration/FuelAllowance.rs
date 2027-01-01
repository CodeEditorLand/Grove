//! # WASM::Engine::Runtime::Contract::WASMConfig::Methods::Configuration::FuelAllowance: Convert the execution budget into wasmtime fuel units
//!
//! ## Contract
//!
//! - `FuelAllowance(&self) -> u64`: returns `u64::MAX` when
//!   `max_execution_time_ms == 0` (no execution budget), otherwise
//!   `max_execution_time_ms * FuelUnitsPerMillisecond`, saturating at
//!   `u64::MAX`.
//!
//! ## Limits
//!
//! - Fuel is a deterministic instruction-count allowance, not wall-clock time:
//!   one wasmtime fuel unit is charged per executed WebAssembly instruction
//!   (with zero-cost structural operators and variable per-byte/per-element
//!   costs). The epoch deadline set in `CreateStore` is the wall-clock bound.
//! - The multiplication saturates rather than wrapping, so a huge millisecond
//!   budget yields the maximum allowance instead of a tiny one.

impl WASMConfiguration {

	/// Convert the configured execution budget into a wasmtime fuel allowance.
	///
	/// `max_execution_time_ms == 0` disables the budget and returns
	/// `u64::MAX`. Otherwise the result is the millisecond budget multiplied by
	/// `FuelUnitsPerMillisecond`, saturating at `u64::MAX`.
	pub fn FuelAllowance(&self) -> u64 {
		if self.max_execution_time_ms == 0 {
			return u64::MAX;
		}

		self.max_execution_time_ms.saturating_mul(FuelUnitsPerMillisecond)
	}
}

use crate::WASM::Engine::Runtime::Contract::{
	FuelUnitsPerMillisecond::Const as FuelUnitsPerMillisecond,
	WASMConfig::WASMConfiguration,
};
