//! # Types::Document::VersionedTextDocumentIdentifier: versioned text document identifier
//!
//! ## Contract
//!
//! - `Struct`: a document `uri` and `version`.
//! - `Struct::new(<Uri>, <Version>) -> Self`: builds the identifier.
//!
//! ## Limits
//!
//! - Does not check the version against a document's current version.

use serde::{Deserialize, Serialize};

pub mod New;

/// Versioned text document identifier
#[derive(Debug, Clone, PartialEq, Eq, Hash, Serialize, Deserialize)]
pub struct Struct {
	/// The text document's uri
	pub uri:String,

	/// The version number of this document
	pub version:i32,
}
