//! # Binary::Build::ServiceRegister::Contract::ServiceRegistrationResult: registration reply
//!
//! ## Contract
//!
//! - `Struct`: success flag, service id, message and timestamp.
//!
//! ## Limits
//!
//! - Data record only.

use serde::{Deserialize, Serialize};

/// Service registration result
#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct Struct {
	/// Registration success
	pub success:bool,

	/// Service ID assigned by Mountain
	pub service_id:Option<String>,

	/// Error message if registration failed
	pub error:Option<String>,

	/// Timestamp
	pub timestamp:u64,
}
