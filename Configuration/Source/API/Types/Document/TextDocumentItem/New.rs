//! # Types::Document::TextDocumentItem::New: build a text document item
//!
//! ## Contract
//!
//! - `Struct::new(<URI>, <LanguageID>, <Version>, <Text>) -> Self`: builds the
//!   item.
//!
//! ## Limits
//!
//! - Stores the fields as given.

impl DocumentTextDocumentItem {
	/// Create a new text document item
	pub fn new(
		uri: String,

		language_id: String,

		version: i32,

		text: String,
	) -> Self {
		Self { language_id, text, uri, version }
	}
}

use super::DocumentTextDocumentItem;
