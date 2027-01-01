//! # WASM::Limit::DefaultTableSize: the default table size
//!
//! ## Contract
//!
//! - `Const: u32 = 1024`: the default table size.
//!
//! ## Limits
//!
//! - A compile-time default only; the runtime reads it when building a module.

/// Default table size
pub const Const: u32 = 1024;
