//! # Types::TextDocumentItem: text document item
//!
//! ## Contract
//!
//! - `TextDocumentItem`: a document `uri`, `language_id`, `version` and `text`.
//! - `TextDocumentItem::new(<Uri>, <LanguageId>, <Version>, <Text>) -> Self`:
//!   builds the item.
//! - `MUST` serialize `language_id` under `languageId`.
//!
//! ## Limits
//!
//! - Does not validate the language identifier or the text encoding.

use serde::{Deserialize, Serialize};

/// Text document item
#[derive(Debug, Clone, PartialEq, Eq, Hash, Serialize, Deserialize)]
pub struct TextDocumentItem {

	/// The text document's uri
	pub uri:String,

	/// The text document's language identifier
	#[serde(rename = "languageId")]
	pub language_id:String,

	/// The version number of this document
	pub version:i32,

	/// The content of the opened text document
	pub text:String,
}

impl TextDocumentItem {

	/// Create a new text document item
	pub fn new(
		uri:String,

		language_id:String,

		version:i32,

		text:String,
	) -> Self {
		Self { language_id, text, uri, version }
	}
}
