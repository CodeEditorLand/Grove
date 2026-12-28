//! # Common::Utils::SleepSeconds: sleep in seconds
//!
//! ## Contract
//!
//! - `Fn(<Sec>)`: sleeps for the specified duration in seconds.
//!
//! ## Limits
//!
//! - Async; it yields to the Tokio timer.

/// Sleeps for the specified duration in seconds.
pub async fn Fn(sec:u64) {

	tokio::time::sleep(tokio::time::Duration::from_secs(sec)).await
}
