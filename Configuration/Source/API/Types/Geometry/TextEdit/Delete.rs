//! # Types::Geometry::TextEdit::Delete: replace a range with nothing
//!
//! ## Contract
//!
//! - `Struct::delete(<Range>) -> Self`: replaces the range with an empty
//!   string.
//!
//! ## Limits
//!
//! - Does not validate the range.

impl Struct {

	/// Delete the text at the given range
	pub fn delete(range:Range) -> Self {
		Self { new_text:String::new(), range }
	}
}

use super::Struct;

use crate::API::Types::Geometry::Range::Struct as Range;
