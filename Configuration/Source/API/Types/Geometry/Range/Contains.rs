//! # Types::Geometry::Range::Contains: inclusive containment test
//!
//! ## Contract
//!
//! - `Struct::contains(<Position>) -> bool`: reports whether the position lies
//!   between `start` and `end` inclusive.
//!
//! ## Limits
//!
//! - Assumes `start <= end`; an inverted range contains nothing.

impl GeometryRange {

	/// Check if the position is in this range
	pub fn contains(&self, position:Position) -> bool {
		position >= self.start && position <= self.end
	}
}

use super::GeometryRange;

use crate::API::Types::Geometry::Position::GeometryPosition as Position;
