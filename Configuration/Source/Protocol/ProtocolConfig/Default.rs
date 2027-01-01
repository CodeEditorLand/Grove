//! # Protocol::ProtocolConfig::Default: default configuration
//!
//! ## Contract
//!
//! - `Default` delegates to `Struct::new`.
//!
//! ## Limits
//!
//! - Same as `new`.

impl Default for ProtocolConfiguration {

	fn default() -> Self { Self::new() }
}

use super::ProtocolConfiguration;
