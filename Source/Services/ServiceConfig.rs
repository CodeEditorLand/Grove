//! # Services::ServiceConfig: how a service is configured
//!
//! ## What this is
//!
//! The two facts a service carries: whether it is enabled, and the name it is
//! known by.
//!
//! ## What it refuses
//!
//! - An unnamed service: `name` is part of the record, so a service cannot
//!   exist that a log line or a lookup cannot refer to.

/// Service configuration
#[derive(Debug, Clone)]
pub struct ServiceConfig {
	/// Enable service
	pub enabled:bool,

	/// Service name
	pub name:String,
}
