//! # Types::Geometry::Location::New: build a location
//!
//! ## Contract
//!
//! - `Struct::new(<URI>, <Range>) -> Self`: builds a location from the two
//!   fields.
//!
//! ## Limits
//!
//! - Stores the URI as given.

impl GeometryLocation {
	/// Create a new location
	pub fn new(uri: String, range: Range) -> Self { Self { range, uri } }
}

use super::GeometryLocation;
use crate::API::Types::Geometry::Range::GeometryRange as Range;
