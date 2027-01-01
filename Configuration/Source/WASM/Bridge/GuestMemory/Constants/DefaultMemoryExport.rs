//! # WASM::Bridge::GuestMemory::Constants::DefaultMemoryExport: memory export name
//!
//! ## Contract
//!
//! - `Const`: `memory`.
//!
//! ## Limits
//!
//! - Callers may override it with a caller-supplied export name.

/// Name of the guest memory export used by default.
pub const Const: &str = "memory";
