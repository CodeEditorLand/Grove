//! # Types::Diagnostic::DiagnosticSeverity: the severity of a diagnostic
//!
//! ## Contract
//!
//! - `DiagnosticDiagnosticSeverity`: the severity codes, `Error = 0`, `Warning = 1`, `Information = 2`,
//!   `Hint = 3`.
//! - `MUST` serialize and deserialize as variant name strings.
//!
//! ## Limits
//!
//! - The integer discriminants are Rust values, not the wire form.

/// The severity of a diagnostic
#[derive(Debug, Clone, Copy, PartialEq, Eq, Hash, Serialize, Deserialize)]
pub enum DiagnosticDiagnosticSeverity {

	/// Not an error, but something to be aware of
	Hint = 3,

	/// Informational
	Information = 2,

	/// Something to warn about
	Warning = 1,

	/// An error
	Error = 0,
}

use serde::{Deserialize, Serialize};
