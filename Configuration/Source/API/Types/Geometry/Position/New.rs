//! # Types::Geometry::Position::New: build a position
//!
//! ## Contract
//!
//! - `Struct::new(<Line>, <Character>) -> Self`: builds the pair.
//!
//! ## Limits
//!
//! - Stores the coordinates as given; no clamping or validation.

impl GeometryPosition {
	/// Create a new position
	pub fn new(line: u32, character: u32) -> Self { Self { character, line } }
}

use super::GeometryPosition;
