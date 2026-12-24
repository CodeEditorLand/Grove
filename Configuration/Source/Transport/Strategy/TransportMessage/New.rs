//! # Transport::Strategy::TransportMessage::New: build a transport message
//!
//! ## Contract
//!
//! - `Struct::new(<MessageType>, <Payload>) -> Self`: assigns a fresh UUID and
//!   Unix timestamp and leaves metadata unset.
//!
//! ## Limits
//!
//! - Panics only if the system clock is before the Unix epoch.

use super::Struct;

use bytes::Bytes;

impl Struct {
	/// Create a new transport message
	pub fn new(message_type:impl Into<String>, payload:Bytes) -> Self {
		Self {
			message_id:uuid::Uuid::new_v4().to_string(),

			message_type:message_type.into(),

			metadata:None,

			payload,

			timestamp:G!(Since(std::time::SystemTime::now())),
		}
	}
}
