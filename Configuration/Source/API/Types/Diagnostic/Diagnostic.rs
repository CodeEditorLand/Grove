//! # Types::Diagnostic::Diagnostic: a diagnostic message
//!
//! ## Contract
//!
//! - `DiagnosticDiagnostic`: a message with range, optional severity, code,
//!   source, tags and related information.
//! - `Struct::new(<Range>, <Message>) -> Self`: builds a diagnostic with only
//!   the range and message set and every optional field `None`.
//! - `MUST` serialize `related_information` under the camelCase
//!   `relatedInformation` wire name (mechanism: `#[serde(rename =
//!   "relatedInformation", alias = "related_information")]`).
//!
//! ## Limits
//!
//! - Does not validate the range or render the message.

pub mod New;

/// A diagnostic message.
#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct DiagnosticDiagnostic {
	/// The range at which the message applies
	pub range: Range,

	/// The diagnostic's severity
	pub severity: Option<DiagnosticSeverity>,

	/// The diagnostic's code
	pub code: Option<DiagnosticCode>,

	/// A human-readable string describing the source of this diagnostic
	pub source: Option<String>,

	/// The diagnostic's message
	pub message: String,

	/// Additional metadata about the diagnostic
	pub tags: Option<Vec<DiagnosticTag>>,

	/// Related diagnostic information
	#[serde(rename = "relatedInformation", alias = "related_information")]
	pub related_information: Option<Vec<DiagnosticRelatedInformation>>,
}

use serde::{Deserialize, Serialize};

use crate::API::Types::{
	Diagnostic::{
		DiagnosticCode::DiagnosticDiagnosticCode as DiagnosticCode,
		DiagnosticRelatedInformation::DiagnosticDiagnosticRelatedInformation as DiagnosticRelatedInformation,
		DiagnosticSeverity::DiagnosticDiagnosticSeverity as DiagnosticSeverity,
		DiagnosticTag::DiagnosticDiagnosticTag as DiagnosticTag,
	},
	Geometry::Range::GeometryRange as Range,
};
