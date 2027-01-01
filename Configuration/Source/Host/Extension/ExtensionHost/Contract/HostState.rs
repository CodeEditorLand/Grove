//! # Host::Extension::ExtensionHost::Contract::HostState: host lifecycle state
//!
//! ## Contract
//!
//! - `ContractHostState`: Created, Initializing, Ready, Running, ShuttingDown, Terminated
//!   and Error host states.
//!
//! ## Limits
//!
//! - State labels only; transitions are owned by the host.

/// Host state
#[derive(Debug, Clone, PartialEq)]
pub enum ContractHostState {

	/// Host has been created but not initialized
	Created,

	/// Host is ready to accept extensions
	Ready,

	/// Host is running with active extensions
	Running,

	/// Host is shutting down
	ShuttingDown,

	/// Host has been terminated
	Terminated,
}

use serde::{Deserialize, Serialize};
