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
pub fn Fn() -> u128 { Hosted::Time::Now_Millis::Fn() as u128 }

use std::time::{SystemTime, UNIX_EPOCH};
