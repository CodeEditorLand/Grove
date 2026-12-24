//! # WASM::Bridge::GuestMemory::Constants::MaxTransferBytes: transfer ceiling
//!
//! ## Contract
//!
//! - `Const`: 64 MiB, the maximum number of bytes one guest transfer may
//!   move.
//!
//! ## Limits
//!
//! - Fixed ceiling; independent of the runtime memory limit.

/// Maximum number of bytes one guest transfer may move.
pub const Const:u32 = 64 * 1024 * 1024;
