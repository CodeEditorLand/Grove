//! # Types::Diagnostic::Diagnostic::New: build a diagnostic
//!
//! ## Contract
//!
//! - `Struct::new(<Range>, <Message>) -> Self`: builds a diagnostic with only
//!   the range and message set and every optional field `None`.
//!
//! ## Limits
//!
//! - Does not validate the range or message.

impl DiagnosticDiagnostic {
	/// Create a new diagnostic
	pub fn new(range: Range, message: String) -> Self {
		Self {
			code: None,

			message,

			range,

			related_information: None,

			severity: None,

			source: None,

			tags: None,
		}
	}
}

use super::DiagnosticDiagnostic;
use crate::API::Types::Geometry::Range::GeometryRange as Range;
