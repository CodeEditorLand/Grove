//! # Types::Completion::CompletionItemDocumentation: completion item documentation
//!
//! ## Contract
//!
//! - `CompletionCompletionItemDocumentation`: untagged documentation value, either a markdown `String` or a
//!   `Value` object.
//! - `MUST` serialize and deserialize as an untagged union of string and value
//!   object.
//!
//! ## Limits
//!
//! - Does not validate the markdown content or the value object's fields.

/// Completion item documentation
#[derive(Debug, Clone, Serialize, Deserialize)]
#[serde(untagged)]
pub enum CompletionCompletionItemDocumentation {

	/// Markdown string
	String(String),

	/// Value object
	Value(CompletionItemDocumentationValue),
}

use serde::{Deserialize, Serialize};

use crate::API::Types::Completion::CompletionItemDocumentationValue::CompletionCompletionItemDocumentationValue as CompletionItemDocumentationValue;
