//! # Host::Runtime::Activation::Event::ActivationReport::New: an empty report
//!
//! ## Contract
//!
//! - `Struct::New() -> Self`: returns an empty report.
//!
//! ## Limits
//!
//! - Delegates to `Default`.

impl EventActivationReport {
	/// An empty report
	pub fn New() -> Self { Self::default() }
}

use super::EventActivationReport;
