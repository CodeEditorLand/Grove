//! # Types::TextEdit: A text change for a document range.
//!
//! ## What this is
//!
//! A text change for a document range.
//!
//! ## What it refuses
//!
//! - A second home: this type and its impls live in this file alone, so the
//!   definition cannot drift from a copy elsewhere in the facade.

use serde::{Deserialize, Serialize};

use crate::API::Types::{Position::Position, Range::Range};

/// A text change for a document range.
#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct TextEdit {
	/// The range of the text document to be manipulated
	pub range:Range,

	/// The new text for the provided range
	pub new_text:String,
}

impl TextEdit {
	/// Create a new text edit
	pub fn new(range:Range, new_text:String) -> Self {
		Self { range, new_text }
	}

	/// Delete the text at the given range
	pub fn delete(range:Range) -> Self {
		Self { range, new_text:String::new() }
	}

	/// Insert the given text at the given position
	pub fn insert(position:Position, new_text:String) -> Self {
		Self { range:Range::empty(position), new_text }
	}

	/// Replace the text at the given range with the given text
	pub fn replace(range:Range, new_text:String) -> Self {
		Self { range, new_text }
	}
}
