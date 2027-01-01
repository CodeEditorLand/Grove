//! # Host::Runtime::Activation::Event::ActivationReport::New: an empty report
//!
//! ## Contract
//!
//! - `Fn() -> EventActivationReport`: returns an empty report.
//!
//! ## Limits
//!
//! - Delegates to `Default`; the report is a boundary payload (not a Container
//!   row), so the builder stays a free function over the body.

/// An empty report
pub fn Fn() -> EventActivationReport { EventActivationReport::default() }

use super::EventActivationReport;
