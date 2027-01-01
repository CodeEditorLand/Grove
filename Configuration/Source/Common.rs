//! # Common: shared utilities, traits, and error types
//!
//! ## Contract
//!
//! - Declares the `Config`, `Error`, `Result`, `Traits`, `Utils` and `Version`
//!   children.
//! - `Result::CommonResultType<<T>>`: alias for `anyhow::Result<T>`;
//!   `Version::Const`: `CARGO_PKG_VERSION`.
//! - `Config`: default timeout (30000 ms), buffer size (8192 bytes), max
//!   retries (3), connection timeout (5000 ms), heartbeat interval (30 s) and
//!   max concurrency (100), one `Const` leaf each.
//! - `Utils`: Unix timestamps in seconds, milliseconds and microseconds,
//!   `GenerateID::Fn()` (timestamp + UUID v4), and millisecond/second sleeps.
//!
//! ## Limits
//!
//! - Does not define error handling or perform I/O; callers own their error
//!   handling.
//! - Timestamp helpers return `0` if the system clock is before the Unix epoch.

pub mod Config;

pub mod Error;

pub mod Result;

pub mod Traits;

pub mod Utils;

pub mod Version;

#[cfg(test)]
mod Test;
