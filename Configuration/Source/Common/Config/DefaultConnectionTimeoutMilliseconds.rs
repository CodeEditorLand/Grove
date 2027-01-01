//! # Common::Config::DefaultConnectionTimeoutMilliseconds: the default connect timeout
//!
//! ## Contract
//!
//! - `Const: u64 = 5000`: default connection timeout in milliseconds.
//!
//! ## Limits
//!
//! - A compile-time default only.

/// Default connection timeout in milliseconds.
pub const Const: u64 = 5000;
