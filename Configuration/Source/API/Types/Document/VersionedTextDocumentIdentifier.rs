//! # Types::Document::VersionedTextDocumentIdentifier: versioned text document identifier
//!
//! ## Contract
//!
//! - `DocumentVersionedTextDocumentIdentifier`: a document `uri` and `version`.
//! - `Struct::new(<URI>, <Version>) -> Self`: builds the identifier.
//!
//! ## Limits
//!
//! - Does not check the version against a document's current version.

pub mod New;

/// Versioned text document identifier
#[derive(Debug, Clone, PartialEq, Eq, Hash, Serialize, Deserialize)]
pub struct DocumentVersionedTextDocumentIdentifier {
	/// The text document's uri
	pub uri: String,

	/// The version number of this document
	pub version: i32,
}

use serde::{Deserialize, Serialize};
