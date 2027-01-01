//! # Common::Config::DefaultMaxConcurrent: the default concurrency limit
//!
//! ## Contract
//!
//! - `Const: usize = 100`: default maximum concurrent operations.
//!
//! ## Limits
//!
//! - A compile-time default only.

/// Default maximum concurrent operations.
pub const Const: usize = 100;
