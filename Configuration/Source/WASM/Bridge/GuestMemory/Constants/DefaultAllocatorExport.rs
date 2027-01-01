//! # WASM::Bridge::GuestMemory::Constants::DefaultAllocatorExport: allocator export name
//!
//! ## Contract
//!
//! - `Const`: `__grove_alloc`.
//!
//! ## Limits
//!
//! - Callers may override it with a caller-supplied allocator name.

/// Name of the guest allocator export used by default.
pub const Const: &str = "__grove_alloc";
