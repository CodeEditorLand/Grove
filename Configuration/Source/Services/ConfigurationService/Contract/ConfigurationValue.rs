//! # Services::ConfigurationService::Contract::ConfigurationValue: stored value
//!
//! ## Contract
//!
//! - `Struct`: JSON value, scope and last-modified timestamp.
//!
//! ## Limits
//!
//! - Data record only.

use serde_json::Value;

use crate::Services::ConfigurationService::Contract::ConfigurationScope::Enum as ConfigurationScope;

/// Configuration value
#[derive(Debug, Clone)]
pub struct Struct {
	/// Value
	pub value:Value,

	/// Scope
	pub scope:ConfigurationScope,

	/// Timestamp of last modification
	pub modified_at:u64,
}
