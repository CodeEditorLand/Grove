//! # WASM::Limit::DefaultMemoryLimitMB: the default memory limit
//!
//! ## Contract
//!
//! - `Const: u64 = 512`: the default memory limit in megabytes.
//!
//! ## Limits
//!
//! - A compile-time default only; the runtime reads it when building
//!   `WASMConfig::default`.

/// Default memory limit in megabytes.
pub const Const: u64 = 512;
