//! # Host::Runtime::Activation::Contract::ActivationError::Trap: read the trap
//!
//! ## Contract
//!
//! - `Enum::trap(&self) -> Option<&Trap>`: returns the trap for `Trap` and
//!   `InstantiationTrap`, `None` otherwise.
//!
//! ## Limits
//!
//! - Without the `wasm` feature there is no typed trap; the method answers
//!   `None`.

impl ContractActivationError {

	/// The trap, when this failure was one
	#[cfg(feature = "wasm")]
	pub fn trap(&self) -> Option<&Trap> {
		match self {
			Self::Trap(trap) | Self::InstantiationTrap(trap) => Some(trap),

			Self::Export(_) | Self::Other(_) => None,
		}
	}

	/// No typed trap without the WASM feature.
	#[cfg(not(feature = "wasm"))]
	pub fn trap(&self) -> Option<&()> { None }
}

#[cfg(feature = "wasm")]
use wasmtime::Trap;

use super::ContractActivationError;
