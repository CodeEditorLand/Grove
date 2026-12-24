//! # Host::Extension::ExtensionHost::Contract::HostState: host lifecycle state
//!
//! ## Contract
//!
//! - `Enum`: Created, Initializing, Ready, Running, ShuttingDown, Terminated
//!   and Error host states.
//!
//! ## Limits
//!
//! - State labels only; transitions are owned by the host.

use serde::{Deserialize, Serialize};

/// Host state
#[derive(Debug, Clone, PartialEq)]
pub enum Enum {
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

/// Host statistics
