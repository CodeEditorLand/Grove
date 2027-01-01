//! # Services::ConfigurationService::Contract::ConfigurationValue: stored value
//!
//! ## Contract
//!
//! - `ContractConfigurationValue`: JSON value, scope and last-modified
//!   timestamp.
//!
//! ## Limits
//!
//! - Data record only.

/// Configuration value
#[derive(Debug, Clone)]
pub struct ContractConfigurationValue {
	/// Value
	pub value: Value,

	/// Scope
	pub scope: ConfigurationScope,

	/// Timestamp of last modification
	pub modified_at: u64,
}

// Kind subject for one stored configuration-value row.
Common::Define_Notice_Kind!(
	ConfigurationValueKind,
	"GroveConfigurationValue",
	ContractConfigurationValue,
	Columns = ["value", "scope", "modified_at"]
);

/// Canonical Container row for one stored configuration value.
pub type ConfigurationValueRow =
	Common::Notice::Container<ConfigurationValueKind>;

use serde_json::Value;

use crate::Services::ConfigurationService::Contract::ConfigurationScope::ContractConfigurationScope as ConfigurationScope;
