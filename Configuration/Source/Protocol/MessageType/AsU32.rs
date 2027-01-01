//! # Protocol::MessageType::AsU32: numeric message type
//!
//! ## Contract
//!
//! - `Enum::AsU32(self) -> u32`: the variant discriminant.
//!
//! ## Limits
//!
//! - Numeric value only.

impl ProtocolMessageType {

	/// Convert to u32
	pub fn AsU32(self) -> u32 { self as u32 }
}

use super::ProtocolMessageType;
