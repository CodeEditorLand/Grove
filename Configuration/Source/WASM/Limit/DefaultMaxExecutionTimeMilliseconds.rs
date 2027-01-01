//! # WASM::Limit::DefaultMaxExecutionTimeMilliseconds: the default execution cap
//!
//! ## Contract
//!
//! - `Const: u64 = 30000`: the default maximum execution time in milliseconds.
//!
//! ## Limits
//!
//! - A compile-time default only; the runtime reads it when building
//!   `WASMConfig::default`.

/// Default maximum execution time in milliseconds
pub const Const: u64 = 30000;
