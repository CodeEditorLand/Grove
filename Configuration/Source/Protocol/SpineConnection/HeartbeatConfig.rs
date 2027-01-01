//! # Protocol::SpineConnection::HeartbeatConfig: heartbeat settings
//!
//! ## Contract
//!
//! - `HeartbeatConfiguration`: interval in seconds, maximum missed heartbeats
//!   and enabled flag.
//! - `Default`: enabled, 30-second interval, three misses.
//!
//! ## Limits
//!
//! - Settings only; no timer.

pub mod Default;

/// Heartbeat configuration for connection monitoring
#[derive(Clone, Debug)]
pub struct HeartbeatConfiguration {
	/// Interval between heartbeats in seconds
	pub interval_seconds: u64,

	/// Maximum number of missed heartbeats before considering connection
	/// lost
	pub max_missed: u32,

	/// Whether heartbeat is enabled
	pub enabled: bool,
}
