//! # WASM::Bridge::HostBridge::Contract::Message::WASMMessage: host-to-WASM message
//!
//! ## Contract
//!
//! - `MessageWASMMessage`: target function and arguments.
//!
//! ## Limits
//!
//! - Arguments are opaque serialized bytes.

/// Message from host to WASM
#[derive(Debug, Clone, serde::Serialize, serde::Deserialize)]
pub struct MessageWASMMessage {
	/// Target function in WASM
	pub function: String,

	/// Arguments
	pub args: Vec<Bytes>,
}

use bytes::Bytes;
