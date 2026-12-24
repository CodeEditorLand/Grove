//! # WASM::Bridge::HostBridge::Contract::Error: bridge error and result
//!
//! ## Contract
//!
//! - Declares `BridgeError` and `BridgeResult`.
//! - `MUST NOT` define a type in this file; each child owns its contract.
//!
//! ## Limits
//!
//! - Nothing at this level: declaration file; each child owns its item.

pub mod BridgeError;

pub mod BridgeResult;
