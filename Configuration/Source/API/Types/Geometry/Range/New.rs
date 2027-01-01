//! # Types::Geometry::Range::New: build a range
//!
//! ## Contract
//!
//! - `Struct::new(<Start>, <End>) -> Self`: builds a range from the endpoints.
//!
//! ## Limits
//!
//! - Does not order the endpoints.

impl GeometryRange {
	/// Create a new range
	pub fn new(start: Position, end: Position) -> Self { Self { end, start } }
}

use super::GeometryRange;
use crate::API::Types::Geometry::Position::GeometryPosition as Position;
