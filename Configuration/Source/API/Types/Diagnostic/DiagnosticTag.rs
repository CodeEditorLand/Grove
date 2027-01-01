//! # Types::Diagnostic::DiagnosticTag: diagnostic tags
//!
//! ## Contract
//!
//! - `DiagnosticDiagnosticTag`: the tag codes, `Unnecessary = 1` and
//!   `Deprecated = 2`.
//! - `MUST` serialize and deserialize as variant name strings.
//!
//! ## Limits
//!
//! - The integer discriminants are Rust values, not the wire form.

/// Diagnostic tags
#[derive(Debug, Clone, Copy, PartialEq, Eq, Hash, Serialize, Deserialize)]
pub enum DiagnosticDiagnosticTag {
	/// Unused or unnecessary code
	Unnecessary = 1,

	/// Deprecated code
	Deprecated = 2,
}

use serde::{Deserialize, Serialize};

use crate::API::Types::Diagnostic::Diagnostic::DiagnosticDiagnostic as Diagnostic;
