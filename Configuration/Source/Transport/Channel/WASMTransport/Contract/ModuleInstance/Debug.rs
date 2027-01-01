//! # Transport::Channel::WASMTransport::Contract::ModuleInstance::Debug: debug formatting
//!
//! ## Contract
//!
//! - `Debug` prints `ModuleInstance { .. }` without the store or instance.
//!
//! ## Limits
//!
//! - Non-exhaustive form only.

impl std::fmt::Debug for ContractModuleInstance {

	fn fmt(&self, f:&mut std::fmt::Formatter<'_>) -> std::fmt::Result {
		f.debug_struct("ModuleInstance").finish_non_exhaustive()
	}
}

use super::ContractModuleInstance;
