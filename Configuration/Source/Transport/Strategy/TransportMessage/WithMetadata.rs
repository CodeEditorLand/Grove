//! # Transport::Strategy::TransportMessage::WithMetadata: set metadata
//!
//! ## Contract
//!
//! - `Struct::WithMetadata(<Metadata>) -> Self`: sets the optional metadata and
//!   returns the message.
//!
//! ## Limits
//!
//! - Metadata is unvalidated JSON.

impl StrategyTransportMessage {
	/// Set metadata for the message
	pub fn WithMetadata(mut self, metadata: serde_json::Value) -> Self {
		self.metadata = Some(metadata);

		self
	}
}

use super::StrategyTransportMessage;
