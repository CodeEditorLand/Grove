//! # Types::VersionedTextDocumentIdentifier: versioned text document identifier
//!
//! ## Contract
//!
//! - `VersionedTextDocumentIdentifier`: a document `uri` and `version`.
//! - `VersionedTextDocumentIdentifier::new(<Uri>, <Version>) -> Self`: builds
//!   the identifier.
//!
//! ## Limits
//!
//! - Does not check the version against a document's current version.

use serde::{Deserialize, Serialize};

/// Versioned text document identifier
#[derive(Debug, Clone, PartialEq, Eq, Hash, Serialize, Deserialize)]
pub struct VersionedTextDocumentIdentifier {

	/// The text document's uri
	pub uri:String,

	/// The version number of this document
	pub version:i32,
}

impl VersionedTextDocumentIdentifier {

	/// Create a new versioned text document identifier
	pub fn new(uri:String, version:i32) -> Self { Self { uri, version } }
}
