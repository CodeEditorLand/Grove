//! # Common::Utils::NowUnixTimestampUS: the current Unix timestamp in microseconds
//!
//! ## Contract
//!
//! - `Fn() -> u128`: returns the current Unix timestamp in microseconds, or `0`
//!   if the clock is before the Unix epoch.
//!
//! ## Limits
//!
//! - Truncates to whole microseconds.

/// Returns the current Unix timestamp in microseconds.
pub fn Fn() -> u128 {

	G!(SystemTime::now()
		.duration_since(UNIX_EPOCH)
		|> Map(|Each| Each.as_micros())
		|> Default)
}

use std::time::{SystemTime, UNIX_EPOCH};
