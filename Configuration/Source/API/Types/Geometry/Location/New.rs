//! # Types::Geometry::Location::New: build a location
//!
//! ## Contract
//!
//! - `Struct::new(<Uri>, <Range>) -> Self`: builds a location from the two
//!   fields.
//!
//! ## Limits
//!
//! - Stores the URI as given.

impl Struct {
	/// Create a new location
	pub fn new(uri:String, range:Range) -> Self { Self { range, uri } }
}

use super::Struct;

use crate::API::Types::Geometry::Range::Struct as Range;
