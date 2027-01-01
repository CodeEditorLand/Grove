//! # Transport::Strategy::TransportState::Display: display formatting
//!
//! ## Contract
//!
//! - `Display` prints the lower-case state names.
//!
//! ## Limits
//!
//! - Lowercase names only.

impl fmt::Display for StrategyTransportState {
	fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
		match self {
			Self::Disconnected => write!(f, "disconnected"),

			Self::Connecting => write!(f, "connecting"),

			Self::Connected => write!(f, "connected"),

			Self::SendPending => write!(f, "send-pending"),

			Self::Reply => write!(f, "reply"),

			Self::Error => write!(f, "error"),

			Self::Closed => write!(f, "closed"),
		}
	}
}

use std::fmt;

use super::StrategyTransportState;
