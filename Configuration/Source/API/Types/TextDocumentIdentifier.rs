//! # Types::TextDocumentIdentifier: text document identifier
//!
//! ## Contract
//!
//! - `TextDocumentIdentifier`: a document `uri`.
//! - `TextDocumentIdentifier::new(<Uri>) -> Self`: builds the identifier.
//!
//! ## Limits
//!
//! - Treats `uri` as an opaque string.

use serde::{Deserialize, Serialize};

/// Text document identifier
#[derive(Debug, Clone, PartialEq, Eq, Hash, Serialize, Deserialize)]
pub struct TextDocumentIdentifier {

	/// The text document's uri
	pub uri:String,
}

impl TextDocumentIdentifier {

	/// Create a new text document identifier
	pub fn new(uri:String) -> Self { Self { uri } }
}
