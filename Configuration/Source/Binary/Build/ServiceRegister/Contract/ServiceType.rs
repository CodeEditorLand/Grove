//! # Binary::Build::ServiceRegister::Contract::ServiceType: service kinds
//!
//! ## Contract
//!
//! - `Enum`: ExtensionHost (0), Configuration (1), Logging, FileSystem,
//!   Terminal, LanguageServer, DebugAdapter, Custom (99).
//!
//! ## Limits
//!
//! - Numeric discriminants are part of the wire format.

use serde::{Deserialize, Serialize};

/// Service type
#[derive(Debug, Clone, Copy, PartialEq, Eq, Hash, Serialize, Deserialize)]
pub enum Enum {
	/// Extension host service
	ExtensionHost = 0,

	/// Configuration service
	Configuration = 1,

	/// Logging service
	Logging = 2,

	/// Custom service
	Custom = 99,
}

/// Service registration result
