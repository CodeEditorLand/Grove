//! # Types::Geometry::TextEdit::Insert: insert text at a position
//!
//! ## Contract
//!
//! - `Struct::insert(<Position>, <NewText>) -> Self`: inserts at the position
//!   via an empty range.
//!
//! ## Limits
//!
//! - Does not validate the position.

impl GeometryTextEdit {
	/// Insert the given text at the given position
	pub fn insert(position: Position, new_text: String) -> Self {
		Self { new_text, range: Range::empty(position) }
	}
}

use super::GeometryTextEdit;
use crate::API::Types::Geometry::{
	Position::GeometryPosition as Position,
	Range::GeometryRange as Range,
};
