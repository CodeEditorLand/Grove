//! # VSCode::DocumentSelector: which documents a feature applies to
//!
//! ## What this is
//!
//! The filter a language feature declares - language, scheme, glob pattern -
//! and the selector type that collects several of them.
//!
//! ## What it refuses
//!
//! - An accidental match: every field is optional, so an empty filter matches
//!   everything by construction rather than by omission.

use serde::{Deserialize, Serialize};

/// Document filter
#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct DocumentFilter {
	/// A language id, like `typescript`
	pub language:Option<String>,

	/// A URI scheme, like `file` or `untitled`
	pub scheme:Option<String>,

	/// A glob pattern, like `*.{ts,js}`
	pub pattern:Option<String>,
}

/// Document selector type
pub type DocumentSelector = Vec<DocumentFilter>;
