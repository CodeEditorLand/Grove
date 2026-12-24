//! # WASM::Bridge::HostBridge::Contract: bridge errors, signatures, messages and callbacks
//!
//! ## Contract
//!
//! - Declares `Callback`, `Error`, `Function`, `Message` and `Signature`.
//! - `MUST NOT` define a type in this file; each child owns its contract.
//!
//! ## Limits
//!
//! - Nothing at this level: declaration file; each category owns its items.

pub mod Callback;

pub mod Error;

pub mod Function;

pub mod Message;

pub mod Signature;
