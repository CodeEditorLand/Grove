//! # Common::Config::DefaultTimeoutMilliseconds: the default operation timeout
//!
//! ## Contract
//!
//! - `Const: u64 = 30000`: default timeout for operations in milliseconds.
//!
//! ## Limits
//!
//! - A compile-time default only.

/// Default timeout for operations in milliseconds.
pub const Const: u64 = 30000;
