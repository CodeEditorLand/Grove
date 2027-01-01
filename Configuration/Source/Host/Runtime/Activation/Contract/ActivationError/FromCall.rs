//! # Host::Runtime::Activation::Contract::ActivationError::FromCall: classify a call error
//!
//! ## Contract
//!
//! - `Enum::FromCall(<Error>) -> Self`: returns `Trap` when the outermost error
//!   downcasts to `wasmtime::Trap`, otherwise `Other`.
//!
//! ## Limits
//!
//! - Inspects only the outermost error; the `anyhow` context chain is not
//!   walked.

impl ContractActivationError {
	/// Classify the error a guest call returned
	///
	/// `wasmtime` reports a trap as an `anyhow::Error` carrying a [`Trap`]
	/// among its context layers, so the lookup walks the chain rather than
	/// formatting the outermost message.
	pub fn FromCall(error: impl Into<anyhow::Error>) -> Self {
		let error = error.into();

		#[cfg(feature = "wasm")]
		{
			return match error.downcast_ref::<Trap>() {
				Some(trap) => Self::Trap(trap.clone()),

				None => Self::Other(error),
			};
		}

		#[cfg(not(feature = "wasm"))]
		{
			Self::Other(error)
		}
	}
}

#[cfg(feature = "wasm")]
use wasmtime::Trap;

use super::ContractActivationError;
