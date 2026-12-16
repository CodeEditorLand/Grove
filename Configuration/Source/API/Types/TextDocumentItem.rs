//! # Types::TextDocumentItem: Text document item
//!
//! ## What this is
//!
//! Text document item
//!
//! ## What it refuses
//!
//! - A second home: this type and its impls live in this file alone, so the
//!   definition cannot drift from a copy elsewhere in the facade.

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
		Self { uri, language_id, version, text }
	}
}
