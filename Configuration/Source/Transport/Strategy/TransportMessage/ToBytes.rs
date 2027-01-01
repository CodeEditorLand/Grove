//! # Transport::Strategy::TransportMessage::ToBytes: JSON encoding
//!
//! ## Contract
//!
//! - `Struct::ToBytes(&self) -> anyhow::Result<Bytes>`: serializes the message
//!   to JSON bytes.
//!
//! ## Limits
//!
//! - Returns an error if JSON serialization fails.

impl StrategyTransportMessage {

	/// Serialize the message to bytes.
	///
	/// # Errors
	///
	/// Returns an error if JSON serialization fails.
	pub fn ToBytes(&self) -> anyhow::Result<Bytes> {
		G!(serde_json::to_vec(self).map(Bytes::from) |> Try_Anyhow("{}"))
	}
}

use bytes::Bytes;

use super::StrategyTransportMessage;
