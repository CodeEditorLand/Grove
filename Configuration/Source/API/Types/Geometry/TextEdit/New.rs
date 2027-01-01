//! # Types::Geometry::TextEdit::New: build a text edit
//!
//! ## Contract
//!
//! - `Struct::new(<Range>, <NewText>) -> Self`: sets the range and new text.
//!
//! ## Limits
//!
//! - Does not validate the range.

impl GeometryTextEdit {
	/// Create a new text edit
	pub fn new(range: Range, new_text: String) -> Self {
		Self { new_text, range }
	}
}

use super::GeometryTextEdit;
use crate::API::Types::Geometry::Range::GeometryRange as Range;
