//! # Host::Runtime::Activation::Contract::ActivationError::FromExport: classify an export error
//!
//! ## Contract
//!
//! - `Enum::FromExport(<Error>) -> Self`: wraps the error as `Export`.
//!
//! ## Limits
//!
//! - Never produces a typed trap.

impl ContractActivationError {
	/// Classify the error of fetching the `activate` export
	pub fn FromExport(error: impl Into<anyhow::Error>) -> Self {
		Self::Export(error.into())
	}
}

use super::ContractActivationError;
