//! # Common::Error::GroveError::Constructors::Transport::CreateWASMRuntimeError: transport error constructor
//!
//! ## Contract
//!
//! - Enum::CreateWASMRuntimeError builds the corresponding Enum variant.
//!
//! ## Limits
//!
//! - Leaves optional fields unset; callers own recovery.

impl ErrorGroveErrorEnum {
	/// Create WASM runtime error
	pub fn CreateWASMRuntimeError(reason: impl Into<String>) -> Self {
		Self::WASMRuntimeError { module_id: None, reason: reason.into() }
	}
}

use crate::Common::Error::GroveError::ErrorGroveErrorEnum;
