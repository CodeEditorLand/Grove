//! # WASM::Bridge::HostBridge::Contract::Callback: host-function callbacks
//!
//! ## Contract
//!
//! - Declares `AsyncCallback`, `HostFunctionCallback` and
//!   `AsyncHostFunctionCallback`.
//! - `MUST NOT` define a type in this file; each child owns its contract.
//!
//! ## Limits
//!
//! - Nothing at this level: declaration file; each child owns its item.

pub mod AsyncCallback;

pub mod AsyncHostFunctionCallback;

pub mod HostFunctionCallback;
