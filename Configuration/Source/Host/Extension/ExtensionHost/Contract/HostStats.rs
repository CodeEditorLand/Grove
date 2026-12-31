//! # Host::Extension::ExtensionHost::Contract::HostStats: host counters
//!
//! ## Contract
//!
//! - `Struct`: loaded/active extension counts, API call count, uptime seconds,
//!   total activation time and WASM memory usage; `Default` zeroes them.
//!
//! ## Limits
//!
//! - Snapshot only; counters are gathered by the host.

/// Host statistics
#[derive(Debug, Clone, Default, Serialize, Deserialize)]
pub struct ContractHostStats {
	/// Number of loaded extensions
	pub loaded_extensions:usize,

	/// Number of active extensions
	pub active_extensions:usize,

	/// Total number of activations
	pub total_activations:u64,

	/// Total activation time in milliseconds
	pub total_activation_time_ms:u64,

	/// Number of API calls made
	pub api_calls:u64,

	/// Number of errors encountered
	pub errors:u64,

	/// Host uptime in seconds
	pub uptime_seconds:u64,
}

use serde::{Deserialize, Serialize};
