//! # Common::Config::DefaultMaxRetries: the default retry count
//!
//! ## Contract
//!
//! - `Const: u32 = 3`: default maximum number of retries.
//!
//! ## Limits
//!
//! - A compile-time default only.

/// Default maximum number of retries.
pub const Const: u32 = 3;
