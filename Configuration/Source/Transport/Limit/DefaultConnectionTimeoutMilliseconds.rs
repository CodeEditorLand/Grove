//! # Transport::Limit::DefaultConnectionTimeoutMilliseconds: default connect timeout
//!
//! ## Contract
//!
//! - `Const: u64 = 5000`: the default connection timeout in milliseconds.
//!
//! ## Limits
//!
//! - A compile-time default only; `TransportConfig::Default` reads it.

/// Default connection timeout
pub const Const: u64 = 5000;
