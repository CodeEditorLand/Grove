//! # Types::CompletionItemDocumentation: Completion item documentation
//!
//! ## What this is
//!
//! Completion item documentation
//!
//! ## What it refuses
//!
//! - A second home: this type and its impls live in this file alone, so the
//!   definition cannot drift from a copy elsewhere in the facade.

use serde::{Deserialize, Serialize};

use crate::API::Types::CompletionItemDocumentationValue::CompletionItemDocumentationValue;

/// Completion item documentation
#[derive(Debug, Clone, Serialize, Deserialize)]
#[serde(untagged)]
pub enum CompletionItemDocumentation {
	/// Markdown string
	String(String),

	/// Value object
	Value(CompletionItemDocumentationValue),
}
