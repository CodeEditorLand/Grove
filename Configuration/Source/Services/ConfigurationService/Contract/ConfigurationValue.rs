//! # Services::ConfigurationService::Contract::ConfigurationValue: stored value
//!
//! ## Contract
//!
//! - `Struct`: JSON value, scope and last-modified timestamp.
//!
//! ## Limits
//!
//! - Data record only.

/// Configuration value
#[derive(Debug, Clone)]
pub struct ContractConfigurationValue {
	/// Value
	pub value:Value,

	/// Scope
	pub scope:ConfigurationScope,

	/// Timestamp of last modification
	pub modified_at:u64,
}

use serde_json::Value;

use crate::Services::ConfigurationService::Contract::ConfigurationScope::ContractConfigurationScope as ConfigurationScope;
