//! # Transport::Strategy::TransportState::Decode: state byte decoding
//!
//! ## Contract
//!
//! - `Enum::Decode(Value) -> Self`: decodes a state byte; an unknown value
//!   reads as `Disconnected`.
//!
//! ## Limits
//!
//! - `pub(crate)` only; unknown bytes fall back to `Disconnected`.

impl StrategyTransportState {

	/// Decodes a state byte; an unknown value reads as `Disconnected`.
	pub(crate) fn Decode(Value:u8) -> Self {
		match Value {
			0 => Self::Disconnected,

			1 => Self::Connecting,

			2 => Self::Connected,

			3 => Self::SendPending,

			4 => Self::Reply,

			5 => Self::Error,

			6 => Self::Closed,

			_ => Self::Disconnected,
		}
	}
}

use super::StrategyTransportState;
