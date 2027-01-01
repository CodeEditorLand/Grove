//! # Types::Geometry::TextEdit::Replace: replace a range's text
//!
//! ## Contract
//!
//! - `Struct::replace(<Range>, <NewText>) -> Self`: sets the range and new
//!   text.
//!
//! ## Limits
//!
//! - Does not validate the range.

impl GeometryTextEdit {
	/// Replace the text at the given range with the given text
	pub fn replace(range: Range, new_text: String) -> Self {
		Self { new_text, range }
	}
}

use super::GeometryTextEdit;
use crate::API::Types::Geometry::Range::GeometryRange as Range;
