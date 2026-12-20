//! # Types::Diagnostic: a diagnostic message
//!
//! ## Contract
//!
//! - `Diagnostic`: a message with range, optional severity, code, source, tags
//!   and related information.
//! - `Diagnostic::new(<Range>, <Message>) -> Self`: builds a diagnostic with
//!   only the range and message set and every optional field `None`.
//!
//! ## Limits
//!
//! - Does not validate the range or render the message.

use serde::{Deserialize, Serialize};

use crate::API::Types::{
	DiagnosticCode::Enum as DiagnosticCode,
	DiagnosticRelatedInformation::Struct as DiagnosticRelatedInformation,
	DiagnosticSeverity::Enum as DiagnosticSeverity,
	DiagnosticTag::Enum as DiagnosticTag,
	Range::Range,
};

/// A diagnostic message.
#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct Diagnostic {

	/// The range at which the message applies
	pub range:Range,

	/// The diagnostic's severity
	pub severity:Option<DiagnosticSeverity>,

	/// The diagnostic's code
	pub code:Option<DiagnosticCode>,

	/// A human-readable string describing the source of this diagnostic
	pub source:Option<String>,

	/// The diagnostic's message
	pub message:String,

	/// Additional metadata about the diagnostic
	pub tags:Option<Vec<DiagnosticTag>>,

	/// Related diagnostic information
	pub related_information:Option<Vec<DiagnosticRelatedInformation>>,
}

impl Diagnostic {

	/// Create a new diagnostic
	pub fn new(range:Range, message:String) -> Self {
		Self {
			code:None,

			message,

			range,

			related_information:None,

			severity:None,

			source:None,

			tags:None,
		}
	}
}
