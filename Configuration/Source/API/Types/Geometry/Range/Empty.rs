//! # Types::Geometry::Range::Empty: a single-position range
//!
//! ## Contract
//!
//! - `Struct::empty(<Position>) -> Self`: returns a range whose start and end
//!   are the position.
//!
//! ## Limits
//!
//! - Keeps the position as given.

impl GeometryRange {
	/// Create a range covering a single position
	pub fn empty(position: Position) -> Self {
		Self { end: position, start: position }
	}
}

use super::GeometryRange;
use crate::API::Types::Geometry::Position::GeometryPosition as Position;
