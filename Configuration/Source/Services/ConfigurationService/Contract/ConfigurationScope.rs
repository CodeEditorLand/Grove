//! # Services::ConfigurationService::Contract::ConfigurationScope: configuration scope
//!
//! ## Contract
//!
//! - `ContractConfigurationScope`: `Global`, `Workspace` and `Extension`.
//!
//! ## Limits
//!
//! - Ordering is part of the enum order.

/// Configuration scope
#[derive(Debug, Clone, Copy, PartialEq, Eq, PartialOrd, Ord, Hash)]
pub enum ContractConfigurationScope {

	/// Global configuration
	Global,

	/// Workspace configuration
	Workspace,

	/// Extension-specific configuration
	Extension,
}
