//! # WASM::Bridge::HostBridge::Contract::Message::HostResponse: host-to-WASM response
//!
//! ## Contract
//!
//! - `MessageHostResponse`: correlating message id, success flag, optional data
//!   and optional error.
//!
//! ## Limits
//!
//! - Data and error are both optional; no invariant ties them together.

/// Response sent from host to WASM
#[derive(Debug, Clone, serde::Serialize, serde::Deserialize)]
pub struct MessageHostResponse {
	/// Correlating message ID
	pub message_id: String,

	/// Success flag
	pub success: bool,

	/// Response data
	pub data: Option<Bytes>,

	/// Error message if failed
	pub error: Option<String>,
}

use bytes::Bytes;
