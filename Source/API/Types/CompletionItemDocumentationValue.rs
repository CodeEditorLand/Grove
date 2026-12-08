//! # Types::CompletionItemDocumentationValue: Completion item documentation value object
//!
//! ## What this is
//!
//! Completion item documentation value object
//!
//! ## What it refuses
//!
//! - A second home: this type and its impls live in this file alone, so the
//!   definition cannot drift from a copy elsewhere in the facade.

use serde::{Deserialize, Serialize};

/// Completion item documentation value object
#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct CompletionItemDocumentationValue {
	/// The kind of documentation
	pub kind:String,

	/// The documentation content
	pub value:String,
}
