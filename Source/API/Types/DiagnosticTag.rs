//! # Types::DiagnosticTag: Diagnostic tags
//!
//! ## What this is
//!
//! Diagnostic tags
//!
//! ## What it refuses
//!
//! - A second home: this type and its impls live in this file alone, so the
//!   definition cannot drift from a copy elsewhere in the facade.

use serde::{Deserialize, Serialize};

use crate::API::Types::Diagnostic::Diagnostic;

/// Diagnostic tags
#[derive(Debug, Clone, Copy, PartialEq, Eq, Hash, Serialize, Deserialize)]
pub enum DiagnosticTag {
	/// Unused or unnecessary code
	Unnecessary = 1,

	/// Deprecated code
	Deprecated = 2,
}
