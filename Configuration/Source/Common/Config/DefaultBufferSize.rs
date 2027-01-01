//! # Common::Config::DefaultBufferSize: the default buffer size
//!
//! ## Contract
//!
//! - `Const: usize = 8192`: default buffer size for I/O operations (8 KiB).
//!
//! ## Limits
//!
//! - A compile-time default only.

/// Default buffer size for I/O operations (8 KiB).
pub const Const: usize = 8192;
