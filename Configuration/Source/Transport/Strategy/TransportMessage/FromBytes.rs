//! # Transport::Strategy::TransportMessage::FromBytes: JSON decoding
//!
//! ## Contract
//!
//! - `Struct::FromBytes(<Bytes>) -> anyhow::Result<Self>`: deserializes a JSON
//!   `TransportMessage`.
//!
//! ## Limits
//!
//! - Returns an error if the bytes are not a valid JSON `TransportMessage`.

use super::Struct;

impl Struct {
	/// Deserialize message from bytes.
	///
	/// # Errors
	///
	/// Returns an error if the bytes are not a valid JSON `TransportMessage`.
	pub fn FromBytes(bytes:&[u8]) -> anyhow::Result<Self> {
		G!(serde_json::from_slice(bytes) |> Try_Anyhow("{}"))
	}
}
