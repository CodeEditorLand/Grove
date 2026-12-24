//! # Transport::Limit: the default transport timeouts
//!
//! ## Contract
//!
//! - Declares the limit constants: `DefaultConnectionTimeoutMilliseconds` and
//!   `DefaultRequestTimeoutMilliseconds`.
//! - `MUST NOT` define a constant in this file; each child owns its constant.
//!
//! ## Limits
//!
//! - Nothing at this level: declaration file; each child owns its value.

pub mod DefaultConnectionTimeoutMilliseconds;

pub mod DefaultRequestTimeoutMilliseconds;
