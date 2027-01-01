//! # Host::Runtime::Activation::Event::ActivationReport::IsComplete: completion test
//!
//! ## Contract
//!
//! - `Fn(&EventActivationReport) -> bool`: true when `failed` is empty.
//!
//! ## Limits
//!
//! - An empty report counts as complete.

/// Whether every attempted extension activated
pub fn Fn(Report: &EventActivationReport) -> bool { Report.failed.is_empty() }

use super::EventActivationReport;
