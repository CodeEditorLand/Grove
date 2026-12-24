//! # Host::Runtime::Activation::Event::ActivationReport::New: an empty report
//!
//! ## Contract
//!
//! - `Struct::New() -> Self`: returns an empty report.
//!
//! ## Limits
//!
//! - Delegates to `Default`.

use super::Struct;

impl Struct {
	/// An empty report
	pub fn New() -> Self { Self::default() }
}
