//! # Types::VersionedTextDocumentIdentifier: Versioned text document identifier
//!
//! ## What this is
//!
//! Versioned text document identifier
//!
//! ## What it refuses
//!
//! - A second home: this type and its impls live in this file alone, so the
//!   definition cannot drift from a copy elsewhere in the facade.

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
