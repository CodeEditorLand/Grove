//! # WASM::Bridge::HostBridge::Contract::Message: host/WASM messages
//!
//! ## Contract
//!
//! - Declares `HostMessage`, `HostResponse` and `WASMMessage`.
//! - `MUST NOT` define a type in this file; each child owns its contract.
//!
//! ## Limits
//!
//! - Nothing at this level: declaration file; each child owns its type.

pub mod HostMessage;

pub mod HostResponse;

pub mod WASMMessage;
