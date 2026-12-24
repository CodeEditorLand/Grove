//! # Host::Extension::ExtensionManager::Contract::ExtensionState: extension lifecycle
//!
//! ## Contract
//!
//! - `Enum`: Discovered, Loading, Loaded, Activating, Active, Deactivating,
//!   Inactive, Failed and Unloaded extension states.
//!
//! ## Limits
//!
//! - State labels only; transitions are owned by the manager.

use serde::{Deserialize, Serialize};

/// Extension state
#[derive(Debug, Clone, Copy, PartialEq, Eq, Serialize, Deserialize)]
pub enum Enum {
	/// Extension is loaded but not activated
	Loaded,

	/// Extension is activated and running
	Activated,

	/// Extension is deactivated
	Deactivated,

	/// Extension encountered an error
	Error,
}

/// Extension statistics
