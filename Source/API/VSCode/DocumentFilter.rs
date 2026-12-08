//! # VSCode::DocumentFilter: the filter a language feature declares
//!
//! ## What this is
//!
//! The triple a feature uses to say which documents it applies to - a language
//! id, a URI scheme and a glob pattern.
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
