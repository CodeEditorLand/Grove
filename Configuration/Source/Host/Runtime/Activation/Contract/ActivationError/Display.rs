//! # Host::Runtime::Activation::Contract::ActivationError::Display: error formatting
//!
//! ## Contract
//!
//! - `Display` formats each variant: a guest trap during activation, a trap
//!   during instantiation, an unavailable export or the inner error.
//!
//! ## Limits
//!
//! - Does not include the context chain.

impl fmt::Display for ContractActivationError {

	fn fmt(&self, formatter:&mut fmt::Formatter<'_>) -> fmt::Result {
		match self {
			#[cfg(feature = "wasm")]
			Self::Trap(trap) => {
				write!(formatter, "guest trapped during activation: {}", trap)
			},

			#[cfg(feature = "wasm")]
			Self::InstantiationTrap(trap) => {
				write!(
					formatter,

					"guest trapped during instantiation: {}",

					trap
				)
			},

			Self::Export(error) => {
				write!(formatter, "activate export unavailable: {}", error)
			},

			Self::Other(error) => write!(formatter, "{}", error),
		}
	}
}

use std::fmt;

use super::ContractActivationError;
