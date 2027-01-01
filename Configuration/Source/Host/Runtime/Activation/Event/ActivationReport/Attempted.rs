//! # Host::Runtime::Activation::Event::ActivationReport::Attempted: attempt count
//!
//! ## Contract
//!
//! - `Fn(&EventActivationReport) -> usize`: `activated.len() + failed.len()`.
//!
//! ## Limits
//!
//! - Counts entries, not unique extensions.

/// How many extensions were attempted
pub fn Fn(Report: &EventActivationReport) -> usize {
	Report.activated.len() + Report.failed.len()
}

use super::EventActivationReport;
