//! # Types::TextEdit: a text change for a document range
//!
//! ## Contract
//!
//! - `TextEdit`: a `range` and its replacement `new_text`.
//! - `TextEdit::new(<Range>, <NewText>) -> Self` and
//!   `TextEdit::replace(<Range>, <NewText>) -> Self`: replace the range's text.
//! - `TextEdit::delete(<Range>) -> Self`: replaces the range with an empty
//!   string.
//! - `TextEdit::insert(<Position>, <NewText>) -> Self`: inserts at the position
//!   via an empty range.
//!
//! ## Limits
//!
//! - Does not apply the edit or check that the range matches the document.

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
		Self { new_text, range }
	}

	/// Delete the text at the given range
	pub fn delete(range:Range) -> Self {
		Self { new_text:String::new(), range }
	}

	/// Insert the given text at the given position
	pub fn insert(position:Position, new_text:String) -> Self {
		Self { new_text, range:Range::empty(position) }
	}

	/// Replace the text at the given range with the given text
	pub fn replace(range:Range, new_text:String) -> Self {
		Self { new_text, range }
	}
}
