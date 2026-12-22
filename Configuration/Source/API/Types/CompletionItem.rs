//! # Types::CompletionItem: completion item
//!
//! ## Contract
//!
//! - `CompletionItem`: a completion entry with label, optional kind, detail,
//!   documentation, preselect flag, sort text and filter text.
//! - `CompletionItem::new(<Label>) -> Self`: builds an item with only the label
//!   set and every optional field `None`.
//! - `MUST` serialize the preselect flag under the `preselect` wire name.
//!
//! ## Limits
//!
//! - Carries no command, insert text or text-edit payload; those are not part
//!   of this surface.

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
			detail:None,

			documentation:None,

			filter_text:None,

			kind:None,

			label,

			preselect:None,

			sort_text:None,
		}
	}
}
