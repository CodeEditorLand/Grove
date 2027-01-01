//! # Transport::Strategy::TransportState::IsUsable: send eligibility predicate
//!
//! ## Contract
//!
//! - `Enum::IsUsable(self) -> bool`: true for `Connected`, `Reply` and `Error`.
//!
//! ## Limits
//!
//! - `pub(crate)` only; predicate only.

impl StrategyTransportState {

	/// Returns `true` when a new send may start from this state.
	pub(crate) fn IsUsable(self) -> bool {
		matches!(self, Self::Connected | Self::Reply | Self::Error)
	}
}

use super::StrategyTransportState;
