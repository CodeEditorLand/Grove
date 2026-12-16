//! # Types::CompletionItem: Completion item
//!
//! ## What this is
//!
//! Completion item
//!
//! ## What it refuses
//!
//! - A second home: this type and its impls live in this file alone, so the
//!   definition cannot drift from a copy elsewhere in the facade.

use serde::{Deserialize, Serialize};

use crate::API::Types::{
	CompletionItemDocumentation::Enum as CompletionItemDocumentation,
	CompletionItemKind::Enum as CompletionItemKind,
};

/// Completion item
#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct CompletionItem {
	/// The label of this completion item
	pub label:String,

	/// The kind of this completion item
	pub kind:Option<CompletionItemKind>,

	/// A human-readable string with additional information
	pub detail:Option<String>,

	/// A human-readable string that represents a doc-comment
	pub documentation:Option<CompletionItemDocumentation>,

	/// Select this item when showing
	#[serde(rename = "preselect")]
	pub preselect:Option<bool>,

	/// A string that should be used when comparing this item with other items
	pub sort_text:Option<String>,

	/// A string that should be used when filtering items
	pub filter_text:Option<String>,
}

impl CompletionItem {
	/// Create a new completion item
	pub fn new(label:String) -> Self {
		Self {
			label,

			kind:None,

			detail:None,

			documentation:None,

			preselect:None,

			sort_text:None,

			filter_text:None,
		}
	}
}
