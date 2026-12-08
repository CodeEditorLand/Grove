//! # Types::DiagnosticSeverity: The severity of a diagnostic
//!
//! ## What this is
//!
//! The severity of a diagnostic
//!
//! ## What it refuses
//!
//! - A second home: this type and its impls live in this file alone, so the
//!   definition cannot drift from a copy elsewhere in the facade.

use serde::{Deserialize, Serialize};

/// The severity of a diagnostic
#[derive(Debug, Clone, Copy, PartialEq, Eq, Hash, Serialize, Deserialize)]
pub enum DiagnosticSeverity {
	/// Not an error, but something to be aware of
	Hint = 3,

	/// Informational
	Information = 2,

	/// Something to warn about
	Warning = 1,

	/// An error
	Error = 0,
}
