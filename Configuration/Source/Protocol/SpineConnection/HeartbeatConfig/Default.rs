//! # Protocol::SpineConnection::HeartbeatConfig::Default: default heartbeat settings
//!
//! ## Contract
//!
//! - `Default`: enabled, 30-second interval, three misses.
//!
//! ## Limits
//!
//! - Same defaults for every connection.

use super::Struct;

/// Default heartbeat configuration: enabled, 30-second interval, three
/// misses.
impl Default for Struct {
	fn default() -> Self {
		Self { enabled:true, interval_seconds:30, max_missed:3 }
	}
}
