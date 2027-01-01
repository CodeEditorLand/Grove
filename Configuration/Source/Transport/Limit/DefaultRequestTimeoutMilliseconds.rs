//! # Transport::Limit::DefaultRequestTimeoutMilliseconds: default request timeout
//!
//! ## Contract
//!
//! - `Const: u64 = 30000`: the default request timeout in milliseconds.
//!
//! ## Limits
//!
//! - A compile-time default only; `TransportConfig::Default` reads it.

/// Default request timeout
pub const Const: u64 = 30000;
