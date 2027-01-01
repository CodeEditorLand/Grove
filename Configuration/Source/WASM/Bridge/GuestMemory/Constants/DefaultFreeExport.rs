//! # WASM::Bridge::GuestMemory::Constants::DefaultFreeExport: deallocator export name
//!
//! ## Contract
//!
//! - `Const`: `__grove_free`.
//!
//! ## Limits
//!
//! - Optional export; the host does not free allocations itself.

/// Name of the optional guest deallocator export.
pub const Const: &str = "__grove_free";
