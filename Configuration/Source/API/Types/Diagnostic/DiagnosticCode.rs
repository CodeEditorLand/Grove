//! # Types::Diagnostic::DiagnosticCode: diagnostic code
//!
//! ## Contract
//!
//! - `DiagnosticDiagnosticCode`: untagged diagnostic code, either a numeric `Number(i64)` or a
//!   `String`.
//! - `MUST` serialize and deserialize as an untagged number-or-string value.
//!
//! ## Limits
//!
//! - Does not constrain the numeric range or the string vocabulary.

/// Diagnostic code
#[derive(Debug, Clone, Serialize, Deserialize)]
#[serde(untagged)]
pub enum DiagnosticDiagnosticCode {

	/// Numeric code
	Number(i64),

	/// String code
	String(String),
}

use serde::{Deserialize, Serialize};

use crate::API::Types::Diagnostic::Diagnostic::DiagnosticDiagnostic as Diagnostic;
