//! # Common: shared utilities, traits, and error types
//!
//! ## Contract
//!
//! - Declares the `Error` and `Traits` children.
//! - `Result<<T>>`: alias for `anyhow::Result<T>`; `Version`:
//!   `CARGO_PKG_VERSION`.
//! - `config`: default timeout (30000 ms), buffer size (8192 bytes), max
//!   retries (3), connection timeout (5000 ms), heartbeat interval (30 s) and
//!   max concurrency (100).
//! - `utils`: Unix timestamps in seconds, milliseconds and microseconds,
//!   `GenerateID()` (timestamp + UUID v4), and millisecond/second sleeps.
//!
//! ## Limits
//!
//! - Does not define error handling or perform I/O; callers own their error
//!   handling.
//! - Timestamp helpers return `0` if the system clock is before the Unix epoch.

pub mod Error;

pub mod Traits;

/// Common result type for Grove operations.
pub type Result<T> = anyhow::Result<T>;

/// Grove library version (from `CARGO_PKG_VERSION`).
pub const Version:&str = env!("CARGO_PKG_VERSION");

/// Default configuration values.
pub mod config {
	/// Default timeout for operations in milliseconds.
	pub const DefaultTimeoutMilliseconds:u64 = 30000;

	/// Default buffer size for I/O operations (8 KiB).
	pub const DefaultBufferSize:usize = 8192;

	/// Default maximum number of retries.
	pub const DefaultMaxRetries:u32 = 3;

	/// Default connection timeout in milliseconds.
	pub const DefaultConnectionTimeoutMilliseconds:u64 = 5000;

	/// Default heartbeat interval in seconds.
	pub const DefaultHeartbeatIntervalSeconds:u64 = 30;

	/// Default maximum concurrent operations.
	pub const DefaultMaxConcurrent:usize = 100;
}

/// Utility functions for common operations.
pub mod utils {
	use std::time::{SystemTime, UNIX_EPOCH};

	/// Returns the current Unix timestamp in seconds.
	pub fn NowUnixTimestamp() -> u64 {
		G!(SystemTime::now()
			.duration_since(UNIX_EPOCH)
			|> Map(|Each| Each.as_secs())
			|> Default)
	}

	/// Returns the current Unix timestamp in milliseconds.
	pub fn NowUnixTimestampMS() -> u128 {
		G!(SystemTime::now()
			.duration_since(UNIX_EPOCH)
			|> Map(|Each| Each.as_millis())
			|> Default)
	}

	/// Returns the current Unix timestamp in microseconds.
	pub fn NowUnixTimestampUS() -> u128 {
		G!(SystemTime::now()
			.duration_since(UNIX_EPOCH)
			|> Map(|Each| Each.as_micros())
			|> Default)
	}

	/// Generates a unique ID string (timestamp + UUID v4).
	pub fn GenerateID() -> String {
		format!("{}-{}", NowUnixTimestampMS(), uuid::Uuid::new_v4())
	}

	/// Sleeps for the specified duration in milliseconds.
	pub async fn SleepMilliseconds(ms:u64) {
		tokio::time::sleep(tokio::time::Duration::from_millis(ms)).await
	}

	/// Sleeps for the specified duration in seconds.
	pub async fn SleepSeconds(sec:u64) {
		tokio::time::sleep(tokio::time::Duration::from_secs(sec)).await
	}
}

#[cfg(test)]
mod Test {
	use super::*;

	#[test]
	fn test_version() {
		assert!(!Version.is_empty());

		assert!(Version.contains('.'));
	}

	#[test]
	fn test_now_unix_timestamp() {
		let ts = utils::NowUnixTimestamp();

		assert!(ts > 0);
	}

	#[test]
	fn test_generate_id() {
		let id1 = utils::GenerateID();

		let id2 = utils::GenerateID();

		assert_ne!(id1, id2);

		assert!(id1.contains('-'));
	}
}
