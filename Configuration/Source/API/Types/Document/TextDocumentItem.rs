//! # Types::Document::TextDocumentItem: text document item
//!
//! ## Contract
//!
//! - `DocumentTextDocumentItem`: a document `uri`, `language_id`, `version` and
//!   `text`.
//! - `Struct::new(<URI>, <LanguageID>, <Version>, <Text>) -> Self`: builds the
//!   item.
//! - `MUST` serialize `language_id` under `languageId`.
//!
//! ## Limits
//!
//! - Does not validate the language identifier or the text encoding.

pub mod New;

/// Text document item
#[derive(Debug, Clone, PartialEq, Eq, Hash, Serialize, Deserialize)]
pub struct DocumentTextDocumentItem {
	/// The text document's uri
	pub uri: String,

	/// The text document's language identifier
	#[serde(rename = "languageId")]
	pub language_id: String,

	/// The version number of this document
	pub version: i32,

	/// The content of the opened text document
	pub text: String,
}

use serde::{Deserialize, Serialize};
