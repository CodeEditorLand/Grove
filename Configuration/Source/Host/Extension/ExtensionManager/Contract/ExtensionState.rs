//! # Host::Extension::ExtensionManager::Contract::ExtensionState: extension lifecycle
//!
//! ## Contract
//!
//! - `ContractExtensionState`: Discovered, Loading, Loaded, Activating, Active, Deactivating,
//!   Inactive, Failed and Unloaded extension states.
//!
//! ## Limits
//!
//! - State labels only; transitions are owned by the manager.

/// Extension state
#[derive(Debug, Clone, Copy, PartialEq, Eq, Serialize, Deserialize)]
pub enum ContractExtensionState {

	/// Extension is loaded but not activated
	Loaded,

	/// Extension is activated and running
	Activated,

	/// Extension is deactivated
	Deactivated,

	/// Extension encountered an error
	Error,
}

use serde::{Deserialize, Serialize};
