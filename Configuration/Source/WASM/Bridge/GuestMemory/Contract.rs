//! # WASM::Bridge::GuestMemory::Contract: the guest-memory contract
//!
//! ## Contract
//!
//! - Declares `GuestMemoryContext`: the host-side view of a guest instance's
//!   exports.
//! - `MUST NOT` define a trait in this file; the child owns the contract.
//!
//! ## Limits
//!
//! - Nothing at this level: declaration file; the child owns its trait.

pub mod GuestMemoryContext;
