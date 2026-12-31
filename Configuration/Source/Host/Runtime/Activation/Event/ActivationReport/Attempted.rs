//! # Host::Runtime::Activation::Event::ActivationReport::Attempted: attempt count
//!
//! ## Contract
//!
//! - `Struct::Attempted(&self) -> usize`: `activated.len() + failed.len()`.
//!
//! ## Limits
//!
//! - Counts entries, not unique extensions.

impl EventActivationReport {
	/// How many extensions were attempted
	pub fn Attempted(&self) -> usize {
		self.activated.len() + self.failed.len()
	}
}

use super::EventActivationReport;
