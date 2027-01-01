//! # Host::Runtime::Activation::Contract::ActivationError::Error: the error source
//!
//! ## Contract
//!
//! - `Error::source(&self)` returns the trap for `Trap`/`InstantiationTrap` and
//!   the inner error for `Export`/`Other`.
//!
//! ## Limits
//!
//! - Does not walk beyond the immediate source.

impl std::error::Error for ContractActivationError {

	fn source(&self) -> Option<&(dyn std::error::Error + 'static)> {
		match self {
			#[cfg(feature = "wasm")]
			Self::Trap(trap) | Self::InstantiationTrap(trap) => Some(trap),

			Self::Export(error) | Self::Other(error) => Some(error.as_ref()),
		}
	}
}

use super::ContractActivationError;
