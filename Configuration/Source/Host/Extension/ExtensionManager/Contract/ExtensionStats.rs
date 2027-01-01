//! # Host::Extension::ExtensionManager::Contract::ExtensionStats: manager counters
//!
//! ## Contract
//!
//! - `ContractExtensionStats`: total loaded/activated/deactivated/failed counts
//!   and total activation time in milliseconds; `Default` zeroes them.
//!
//! ## Limits
//!
//! - Counters only.

/// Extension statistics
#[derive(Debug, Clone, Default, Serialize, Deserialize)]
pub struct ContractExtensionStats {
	/// Total number of extensions loaded
	pub total_loaded: usize,

	/// Total number of extensions activated
	pub total_activated: usize,

	/// Total number of extensions deactivated
	pub total_deactivated: usize,

	/// Total activation time in milliseconds
	pub total_activation_time_ms: u64,

	/// Number of errors encountered
	pub errors: u64,
}

// Kind subject for one extension-manager statistics snapshot row.
Common::Define_Notice_Kind!(
	ExtensionStatsKind,
	"GroveExtensionStats",
	ContractExtensionStats,
	Columns = [
		"total_loaded",
		"total_activated",
		"total_deactivated",
		"total_activation_time_ms",
		"errors"
	]
);

/// Canonical Container row for one extension-manager statistics snapshot.
pub type ExtensionStatsRow = Common::Notice::Container<ExtensionStatsKind>;

use serde::{Deserialize, Serialize};
