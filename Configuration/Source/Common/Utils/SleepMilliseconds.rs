//! # Common::Utils::SleepMilliseconds: sleep in milliseconds
//!
//! ## Contract
//!
//! - `Fn(<Ms>)`: sleeps for the specified duration in milliseconds.
//!
//! ## Limits
//!
//! - Async; it yields to the Tokio timer.

/// Sleeps for the specified duration in milliseconds.
pub async fn Fn(ms:u64) {

	tokio::time::sleep(tokio::time::Duration::from_millis(ms)).await
}
