//! # Host::Extension::ExtensionManager::Contract::ExtensionStats: manager counters
//!
//! ## Contract
//!
//! - `Struct`: total loaded/activated/deactivated/failed counts and total
//!   activation time in milliseconds; `Default` zeroes them.
//!
//! ## Limits
//!
//! - Counters only.

/// Extension statistics
#[derive(Debug, Clone, Default, Serialize, Deserialize)]
pub struct ContractExtensionStats {
	/// Total number of extensions loaded
	pub total_loaded:usize,

	/// Total number of extensions activated
	pub total_activated:usize,

	/// Total number of extensions deactivated
	pub total_deactivated:usize,

	/// Total activation time in milliseconds
	pub total_activation_time_ms:u64,

	/// Number of errors encountered
	pub errors:u64,
}

use serde::{Deserialize, Serialize};
