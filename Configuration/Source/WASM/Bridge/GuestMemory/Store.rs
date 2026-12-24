//! # WASM::Bridge::GuestMemory::Store: the store/instance pair
//!
//! ## Contract
//!
//! - Declares `StoreInstance`: a `Store` paired with the `Instance` whose
//!   exports the host is accessing.
//! - `MUST NOT` define a type in this file; the child owns the type.
//!
//! ## Limits
//!
//! - Nothing at this level: declaration file; the child owns its type.

pub mod StoreInstance;
