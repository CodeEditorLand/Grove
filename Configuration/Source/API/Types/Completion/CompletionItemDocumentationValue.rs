//! # Types::Completion::CompletionItemDocumentationValue: completion item documentation value object
//!
//! ## Contract
//!
//! - `CompletionCompletionItemDocumentationValue`: documentation content as a
//!   `kind` and a `value` string.
//!
//! ## Limits
//!
//! - Treats `kind` as an unconstrained string; it does not validate known kind
//!   names.

/// Completion item documentation value object
#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct CompletionCompletionItemDocumentationValue {
	/// The kind of documentation
	pub kind: String,

	/// The documentation content
	pub value: String,
}

use serde::{Deserialize, Serialize};
