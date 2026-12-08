//! # Types::DiagnosticCode: Diagnostic code
//!
//! ## What this is
//!
//! Diagnostic code
//!
//! ## What it refuses
//!
//! - A second home: this type and its impls live in this file alone, so the
//!   definition cannot drift from a copy elsewhere in the facade.

use serde::{Deserialize, Serialize};

use crate::API::Types::Diagnostic::Diagnostic;

/// Diagnostic code
#[derive(Debug, Clone, Serialize, Deserialize)]
#[serde(untagged)]
pub enum DiagnosticCode {
	/// Numeric code
	Number(i64),

	/// String code
	String(String),
}
