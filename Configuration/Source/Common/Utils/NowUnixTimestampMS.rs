//! # Common::Utils::NowUnixTimestampMS: the current Unix timestamp in milliseconds
//!
//! ## Contract
//!
//! - `Fn() -> u128`: returns the current Unix timestamp in milliseconds, or `0`
//!   if the clock is before the Unix epoch.
//!
//! ## Limits
//!
//! - Truncates to whole milliseconds.

/// Returns the current Unix timestamp in milliseconds.
pub fn Fn() -> u128 {

	G!(SystemTime::now()
		.duration_since(UNIX_EPOCH)
		|> Map(|Each| Each.as_millis())
		|> Default)
}

use std::time::{SystemTime, UNIX_EPOCH};
