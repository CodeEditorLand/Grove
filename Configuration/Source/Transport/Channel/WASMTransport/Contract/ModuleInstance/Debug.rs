//! # Transport::Channel::WASMTransport::Contract::ModuleInstance::Debug: debug formatting
//!
//! ## Contract
//!
//! - `Debug` prints `ModuleInstance { .. }` without the store or instance.
//!
//! ## Limits
//!
//! - Non-exhaustive form only.

use super::Struct;

impl std::fmt::Debug for Struct {
	fn fmt(&self, f:&mut std::fmt::Formatter<'_>) -> std::fmt::Result {
		f.debug_struct("ModuleInstance").finish_non_exhaustive()
	}
}

/// WASM transport for direct module communication
