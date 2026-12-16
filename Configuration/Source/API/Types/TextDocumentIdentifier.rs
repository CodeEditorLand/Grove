//! # Types::TextDocumentIdentifier: Text document identifier
//!
//! ## What this is
//!
//! Text document identifier
//!
//! ## What it refuses
//!
//! - A second home: this type and its impls live in this file alone, so the
//!   definition cannot drift from a copy elsewhere in the facade.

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
