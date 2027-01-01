//! # Services::ServiceConfig: how a service is configured
//!
//! ## Contract
//!
//! - `Struct { enabled: bool, name: String }`: the two facts a service carries,
//!   whether it is enabled and the name it is known by.
//! - `MUST` expose a `name` field: `name` is a required `String`, not an
//!   `Option`, so every record has a field a log line or lookup can read.
//!
//! ## Limits
//!
//! - Does not reject an empty `name`; any `String` is accepted.
//! - Holds no defaults or behaviour; it is a plain data record.

/// The enabled flag and name a service is configured with.
#[derive(Debug, Clone)]
pub struct ServiceConfiguration {
	/// Whether the service is enabled.
	pub enabled: bool,

	/// The name the service is known by; may be empty.
	pub name: String,
}

// Kind subject for one service-configuration row.
Common::Define_Notice_Kind!(
	ServiceConfigKind,
	"GroveServiceConfig",
	ServiceConfiguration,
	Columns = ["enabled", "name"]
);

/// Canonical Container row for one service configuration.
pub type ServiceConfigRow = Common::Notice::Container<ServiceConfigKind>;
