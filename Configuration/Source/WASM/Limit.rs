//! # WASM::Limit: the default runtime limits
//!
//! ## Contract
//!
//! - Declares the limit constants: `DefaultMemoryLimitMB`,
//!   `DefaultMaxExecutionTimeMilliseconds` and `DefaultTableSize`.
//! - `MUST NOT` define a constant in this file; each child owns its constant.
//!
//! ## Limits
//!
//! - Nothing at this level: declaration file; each child owns its value.

pub mod DefaultMaxExecutionTimeMilliseconds;

pub mod DefaultMemoryLimitMB;

pub mod DefaultTableSize;
