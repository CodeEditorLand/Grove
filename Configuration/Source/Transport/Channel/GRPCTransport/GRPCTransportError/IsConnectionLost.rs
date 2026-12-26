//! # Transport::Channel::GRPCTransport::GRPCTransportError::IsConnectionLost: channel predicate
//!
//! ## Contract
//!
//! - `Enum::IsConnectionLost(&self) -> bool`: true when the error means the
//!   channel can no longer be used (`NotConnected` or `ConnectionFailed`).
//!
//! ## Limits
//!
//! - Predicate only; does not clear the channel.

impl Enum {

	/// Returns `true` when the error means the channel can no longer be used.
	pub(in crate::Transport::Channel::GRPCTransport) fn IsConnectionLost(
		&self,
	) -> bool {
		matches!(self, Self::NotConnected | Self::ConnectionFailed(_))
	}
}

use super::Enum;
