//! # Common::Error::GroveError::Constructors::Transport::CreateWASMRuntimeError: transport error constructor
//!
//! ## Contract
//!
//! - Enum::CreateWASMRuntimeError builds the corresponding Enum variant.
//!
//! ## Limits
//!
//! - Leaves optional fields unset; callers own recovery.

use crate::Common::Error::GroveError::Enum;

impl Enum {
	/// Create WASM runtime error
	pub fn CreateWASMRuntimeError(reason:impl Into<String>) -> Self {
		Self::WASMRuntimeError { module_id:None, reason:reason.into() }
	}
}
