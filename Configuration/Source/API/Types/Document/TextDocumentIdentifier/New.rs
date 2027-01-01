//! # Types::Document::TextDocumentIdentifier::New: build a document identifier
//!
//! ## Contract
//!
//! - `Struct::new(<URI>) -> Self`: builds the identifier.
//!
//! ## Limits
//!
//! - Stores the URI as given.

impl DocumentTextDocumentIdentifier {
	/// Create a new text document identifier
	pub fn new(uri: String) -> Self { Self { uri } }
}

use super::DocumentTextDocumentIdentifier;
