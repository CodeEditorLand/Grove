//! # Types::Document::TextDocumentIdentifier: text document identifier
//!
//! ## Contract
//!
//! - `DocumentTextDocumentIdentifier`: a document `uri`.
//! - `Struct::new(<URI>) -> Self`: builds the identifier.
//!
//! ## Limits
//!
//! - Treats `uri` as an opaque string.

pub mod New;

/// Text document identifier
#[derive(Debug, Clone, PartialEq, Eq, Hash, Serialize, Deserialize)]
pub struct DocumentTextDocumentIdentifier {

	/// The text document's uri
	pub uri:String,
}

use serde::{Deserialize, Serialize};
