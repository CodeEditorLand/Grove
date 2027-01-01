//! # Transport::TransportConfig::Default: the default configuration
//!
//! ## Contract
//!
//! - `Default::default() -> Struct`: the two `Limit` timeout constants, 3
//!   retries, a 1 s retry delay, keepalive on and a 30 s keepalive interval.
//!
//! ## Limits
//!
//! - Does not validate the values against any transport.

impl Default for TransportConfiguration {
	fn default() -> Self {
		Self {
			ConnectionTimeout: Duration::from_millis(
				DefaultConnectionTimeoutMilliseconds,
			),

			KeepaliveEnabled: true,

			KeepaliveInterval: Duration::from_secs(30),

			MaximumRetries: 3,

			RequestTimeout: Duration::from_millis(
				DefaultRequestTimeoutMilliseconds,
			),

			RetryDelay: Duration::from_millis(1000),
		}
	}
}

use std::time::Duration;

use super::TransportConfiguration;
use crate::Transport::Limit::{
	DefaultConnectionTimeoutMilliseconds::Const as DefaultConnectionTimeoutMilliseconds,
	DefaultRequestTimeoutMilliseconds::Const as DefaultRequestTimeoutMilliseconds,
};
