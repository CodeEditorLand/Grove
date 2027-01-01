//! # Host::Runtime::Activation::Contract::ActivationError::FromInstantiation: classify an instantiation error
//!
//! ## Contract
//!
//! - `Enum::FromInstantiation(<Error>) -> Self`: returns `InstantiationTrap` on
//!   an outermost `Trap`, otherwise `Other` with the context `"Failed to
//!   instantiate WASM module"`.
//!
//! ## Limits
//!
//! - Inspects only the outermost error.

impl ContractActivationError {

	/// Classify the error an instantiation returned
	pub fn FromInstantiation(error:impl Into<anyhow::Error>) -> Self {
		let error = error.into();

		#[cfg(feature = "wasm")]
		{
			return match error.downcast_ref::<Trap>() {
				Some(trap) => Self::InstantiationTrap(trap.clone()),

				None => {
					Self::Other(
						error.context("Failed to instantiate WASM module"),
					)
				},
			};
		}

		#[cfg(not(feature = "wasm"))]
		{
			Self::Other(error.context("Failed to instantiate WASM module"))
		}
	}
}

#[cfg(feature = "wasm")]
use wasmtime::Trap;

use super::ContractActivationError;
