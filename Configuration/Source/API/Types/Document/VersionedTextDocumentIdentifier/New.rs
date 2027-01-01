//! # Types::Document::VersionedTextDocumentIdentifier::New: build a versioned identifier
//!
//! ## Contract
//!
//! - `Struct::new(<URI>, <Version>) -> Self`: builds the identifier.
//!
//! ## Limits
//!
//! - Does not check the version against a document.

impl DocumentVersionedTextDocumentIdentifier {
	/// Create a new versioned text document identifier
	pub fn new(uri: String, version: i32) -> Self { Self { uri, version } }
}

use super::DocumentVersionedTextDocumentIdentifier;
