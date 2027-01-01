//! # Protocol::MessageType::FromU32: parse a numeric message type
//!
//! ## Contract
//!
//! - `Enum::FromU32(value) -> Option<Self>`: maps `0..=6` to the variant and
//!   returns `None` outside that range.
//!
//! ## Limits
//!
//! - Refuses an unknown numeric message type (mechanism: `Option`).

impl ProtocolMessageType {

	/// Convert from u32
	pub fn FromU32(value:u32) -> Option<Self> {
		match value {
			0 => Some(Self::Heartbeat),

			1 => Some(Self::Register),

			2 => Some(Self::Unregister),

			3 => Some(Self::Event),

			4 => Some(Self::Request),

			5 => Some(Self::Response),

			6 => Some(Self::Error),

			_ => None,
		}
	}
}

use super::ProtocolMessageType;
