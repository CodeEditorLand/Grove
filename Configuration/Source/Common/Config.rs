//! # Common::Config: the shared default configuration values
//!
//! ## Contract
//!
//! - Declares one `Const` leaf per default: `DefaultTimeoutMilliseconds` (30000
//!   ms), `DefaultBufferSize` (8192 bytes), `DefaultMaxRetries` (3),
//!   `DefaultConnectionTimeoutMilliseconds` (5000 ms),
//!   `DefaultHeartbeatIntervalSeconds` (30 s) and `DefaultMaxConcurrent` (100).
//! - `MUST NOT` define a constant in this file; each child owns its value.
//!
//! ## Limits
//!
//! - Nothing at this level: declaration file; each child owns its constant.

pub mod DefaultBufferSize;

pub mod DefaultConnectionTimeoutMilliseconds;

pub mod DefaultHeartbeatIntervalSeconds;

pub mod DefaultMaxConcurrent;

pub mod DefaultMaxRetries;

pub mod DefaultTimeoutMilliseconds;
