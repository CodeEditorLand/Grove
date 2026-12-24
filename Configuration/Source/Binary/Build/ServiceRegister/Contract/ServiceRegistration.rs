//! # Binary::Build::ServiceRegister::Contract::ServiceRegistration: service record
//!
//! ## Contract
//!
//! - `Struct`: service name, type, version, endpoint, capabilities and
//!   metadata.
//!
//! ## Limits
//!
//! - Data record only.

use serde::{Deserialize, Serialize};

use crate::Binary::Build::ServiceRegister::Contract::ServiceType::Enum as ServiceType;

/// Service registration information
#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct Struct {
	/// Service name
	pub name:String,

	/// Service type
	pub service_type:ServiceType,

	/// Service version
	pub version:String,

	/// Service endpoint
	pub endpoint:String,

	/// Service capabilities
	pub capabilities:Vec<String>,

	/// Metadata
	pub metadata:serde_json::Value,
}

/// Service type
