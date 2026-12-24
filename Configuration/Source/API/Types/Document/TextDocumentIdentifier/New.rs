//! # Types::Document::TextDocumentIdentifier::New: build a document identifier
//!
//! ## Contract
//!
//! - `Struct::new(<Uri>) -> Self`: builds the identifier.
//!
//! ## Limits
//!
//! - Stores the URI as given.

use super::Struct;

impl Struct {
	/// Create a new text document identifier
	pub fn new(uri:String) -> Self { Self { uri } }
}
