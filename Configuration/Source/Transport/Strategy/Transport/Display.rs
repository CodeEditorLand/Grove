//! # Transport::Strategy::Transport::Display: display formatting
//!
//! ## Contract
//!
//! - `Display` prints `Transport(<kind>)`.
//!
//! ## Limits
//!
//! - Text only.

impl fmt::Display for StrategyTransport {
	fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
		write!(f, "Transport({})", self.TransportType())
	}
}

use std::fmt;

use super::StrategyTransport;
