//! # WASM::Bridge::HostBridge::Contract::Callback::HostFunctionCallback: sync callback type
//!
//! ## Contract
//!
//! - `Type`: `fn(Vec<Bytes>) -> Result<Bytes>`.
//!
//! ## Limits
//!
//! - Function pointer only; no captured state.

use anyhow::Result;
use bytes::Bytes;

/// Host function callback type
pub type Type = fn(Vec<Bytes>) -> Result<Bytes>;
