//! # Types::Document::TextDocumentIdentifier: text document identifier
//!
//! ## Contract
//!
//! - `Struct`: a document `uri`.
//! - `Struct::new(<Uri>) -> Self`: builds the identifier.
//!
//! ## Limits
//!
//! - Treats `uri` as an opaque string.

use serde::{Deserialize, Serialize};

pub mod New;

/// Text document identifier
#[derive(Debug, Clone, PartialEq, Eq, Hash, Serialize, Deserialize)]
pub struct Struct {
	/// The text document's uri
	pub uri:String,
}
