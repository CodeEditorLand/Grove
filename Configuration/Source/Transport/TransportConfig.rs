//! # Transport::TransportConfig: timeout, retry and keepalive settings
//!
//! ## Contract
//!
//! - `TransportConfiguration`: connection and request timeouts, maximum
//!   retries, retry delay, keepalive flag and keepalive interval.
//! - `Default`: installs the two `Limit` timeout constants, 3 retries, a 1 s
//!   retry delay, keepalive on and a 30 s keepalive interval.
//! - `New`, `WithConnectionTimeout`, `WithRequestTimeout`,
//!   `WithMaximumRetries`, `WithRetryDelay` and `WithKeepalive`: each `With*`
//!   sets one field and returns `self`.
//!
//! ## Limits
//!
//! - A plain configuration value; it does not open or validate a transport.

pub mod Default;

pub mod New;

pub mod WithConnectionTimeout;

pub mod WithKeepalive;

pub mod WithMaximumRetries;

pub mod WithRequestTimeout;

pub mod WithRetryDelay;

/// Transport configuration.
#[derive(Debug, Clone)]
pub struct TransportConfiguration {
	/// Connection timeout.
	pub ConnectionTimeout: Duration,

	/// Request timeout.
	pub RequestTimeout: Duration,

	/// Maximum number of retries.
	pub MaximumRetries: u32,

	/// Delay between retries.
	pub RetryDelay: Duration,

	/// Whether keepalive is enabled.
	pub KeepaliveEnabled: bool,

	/// Keepalive interval.
	pub KeepaliveInterval: Duration,
}

use std::time::Duration;
