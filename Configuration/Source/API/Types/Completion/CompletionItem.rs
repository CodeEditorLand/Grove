//! # Types::Completion::CompletionItem: completion item
//!
//! ## Contract
//!
//! - `CompletionCompletionItem`: a completion entry with label, optional kind,
//!   detail, documentation, preselect flag, sort text and filter text.
//! - `Struct::new(<Label>) -> Self`: builds an item with only the label set and
//!   every optional field `None`.
//! - `MUST` serialize the preselect flag under the `preselect` wire name and
//!   the sort and filter text under the camelCase `sortText` and `filterText`
//!   wire names (mechanism: `#[serde(rename = ...)]` with the old snake_case
//!   spelling kept as an alias).
//!
//! ## Limits
//!
//! - Carries no command, insert text or text-edit payload; those are not part
//!   of this surface.

pub mod New;

/// Completion item
#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct CompletionCompletionItem {
	/// The label of this completion item
	pub label: String,

	/// The kind of this completion item
	pub kind: Option<CompletionItemKind>,

	/// A human-readable string with additional information
	pub detail: Option<String>,

	/// A human-readable string that represents a doc-comment
	pub documentation: Option<CompletionItemDocumentation>,

	/// Select this item when showing
	#[serde(rename = "preselect")]
	pub preselect: Option<bool>,

	/// A string that should be used when comparing this item with other items
	#[serde(rename = "sortText", alias = "sort_text")]
	pub sort_text: Option<String>,

	/// A string that should be used when filtering items
	#[serde(rename = "filterText", alias = "filter_text")]
	pub filter_text: Option<String>,
}

use serde::{Deserialize, Serialize};

use crate::API::Types::Completion::{
	CompletionItemDocumentation::CompletionCompletionItemDocumentation as CompletionItemDocumentation,
	CompletionItemKind::CompletionCompletionItemKind as CompletionItemKind,
};
