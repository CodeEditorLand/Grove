//! # Transport::Strategy::TransportMessage::New: build a transport message
//!
//! ## Contract
//!
//! - `Struct::new(<MessageType>, <Payload>) -> Self`: assigns a fresh UUID and
//!   Unix timestamp and leaves metadata unset.
//!
//! ## Limits
//!
//! - A clock before the Unix epoch records `0`.

impl StrategyTransportMessage {
	/// Create a new transport message
	pub fn new(message_type: impl Into<String>, payload: Bytes) -> Self {
		Self {
			message_id: Hosted::Identity::UUID::Mint(),

			message_type: message_type.into(),

			metadata: None,

			payload,

			timestamp: Hosted::Time::Now_Seconds::Fn(),
		}
	}
}

use bytes::Bytes;

use super::StrategyTransportMessage;
