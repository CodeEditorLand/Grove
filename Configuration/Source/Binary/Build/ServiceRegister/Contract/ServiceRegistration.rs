//! # Binary::Build::ServiceRegister::Contract::ServiceRegistration: service record
//!
//! ## Contract
//!
//! - `ContractServiceRegistration`: service name, type, version, endpoint,
//!   capabilities and metadata.
//!
//! ## Limits
//! - Classification: external serde wire DTO for the gRPC service-registration
//!   protocol — boundary payload preserved verbatim, not a Container row.
//!
//! - Data record only.

/// Service registration information
#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct ContractServiceRegistration {
	/// Service name
	pub name: String,

	/// Service type
	pub service_type: ServiceType,

	/// Service version
	pub version: String,

	/// Service endpoint
	pub endpoint: String,

	/// Service capabilities
	pub capabilities: Vec<String>,

	/// Metadata
	pub metadata: serde_json::Value,
}

use serde::{Deserialize, Serialize};

use crate::Binary::Build::ServiceRegister::Contract::ServiceType::ContractServiceType as ServiceType;
