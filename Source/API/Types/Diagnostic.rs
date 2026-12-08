//! # Types::Diagnostic: A diagnostic message.
//!
//! ## What this is
//!
//! A diagnostic message.
//!
//! ## What it refuses
//!
//! - A second home: this type and its impls live in this file alone, so the
//!   definition cannot drift from a copy elsewhere in the facade.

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
			range,

			severity:None,

			code:None,

			source:None,

			message,

			tags:None,

			related_information:None,
		}
	}
}
