//! # WASM::Bridge::HostBridge::Contract::Message::HostMessage: WASM-to-host message
//!
//! ## Contract
//!
//! - `MessageHostMessage`: message id, function name, serialized arguments and
//!   optional callback token.
//!
//! ## Limits
//!
//! - Arguments are opaque serialized bytes.

/// Message sent from WASM to host
#[derive(Debug, Clone, serde::Serialize, serde::Deserialize)]
pub struct MessageHostMessage {
	/// Message ID for correlation
	pub message_id: String,

	/// Function name to call
	pub function: String,

	/// Serialized arguments
	pub args: Vec<Bytes>,

	/// Callback token for async responses
	pub callback_token: Option<u64>,
}

use bytes::Bytes;
