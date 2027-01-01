//! # Transport::Strategy::TransportState::Encode: state byte encoding
//!
//! ## Contract
//!
//! - `Enum::Encode(self) -> u8`: encodes the state as its discriminant byte.
//!
//! ## Limits
//!
//! - `pub(crate)` only; the byte is not a wire format.

impl StrategyTransportState {

	/// Encodes the state as the byte stored in an atomic.
	pub(crate) fn Encode(self) -> u8 { self as u8 }
}

use super::StrategyTransportState;
