//! # Common::Utils::NowUnixTimestamp: the current Unix timestamp in seconds
//!
//! ## Contract
//!
//! - `Fn() -> u64`: returns the current Unix timestamp in seconds, or `0` if
//!   the clock is before the Unix epoch.
//!
//! ## Limits
//!
//! - Truncates to whole seconds.

/// Returns the current Unix timestamp in seconds.
pub fn Fn() -> u64 {

	G!(SystemTime::now()
		.duration_since(UNIX_EPOCH)
		|> Map(|Each| Each.as_secs())
		|> Default)
}

use std::time::{SystemTime, UNIX_EPOCH};
