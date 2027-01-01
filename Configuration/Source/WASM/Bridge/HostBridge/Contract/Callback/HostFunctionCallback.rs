//! # WASM::Bridge::HostBridge::Contract::Callback::HostFunctionCallback: sync callback type
//!
//! ## Contract
//!
//! - `CallbackHostFunctionCallback`: `fn(Vec<Bytes>) -> Result<Bytes>`.
//!
//! ## Limits
//!
//! - Function pointer only; no captured state.

/// Host function callback type
pub type CallbackHostFunctionCallback = fn(Vec<Bytes>) -> Result<Bytes>;

use anyhow::Result;

use bytes::Bytes;
