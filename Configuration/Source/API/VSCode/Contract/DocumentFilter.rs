//! # VSCode::Contract::DocumentFilter: the filter a language feature declares
//!
//! ## Contract
//!
//! - `ContractDocumentFilter`: holds optional `language`, `scheme` and
//!   `pattern` filters, serialized under those names.
//! - `MUST` treat each field as optional: an unset field imposes no constraint.
//!
//! ## Limits
//!
//! - Does not match a document against the filter; matching semantics belong to
//!   the consumer.
//! - Does not validate the glob pattern or scheme.

/// A document filter: optional language id, URI scheme and glob pattern.
#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct ContractDocumentFilter {
	/// A language id, like `typescript`
	pub language: Option<String>,

	/// A URI scheme, like `file` or `untitled`
	pub scheme: Option<String>,

	/// A glob pattern, like `*.{ts,js}`
	pub pattern: Option<String>,
}

use serde::{Deserialize, Serialize};
