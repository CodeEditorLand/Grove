//! # WASM::Bridge::GuestMemory::Support: shared guest memory helpers
//!
//! ## Contract
//!
//! - Declares `ReadMemory`, `WriteMemory` and `CallAllocator`: the shared
//!   helpers used by both trait impls.
//! - `MUST NOT` define a helper in this file; each child owns one.
//!
//! ## Limits
//!
//! - Nothing at this level: declaration file; each child owns its helper.

pub mod CallAllocator;

pub mod ReadMemory;

pub mod WriteMemory;
