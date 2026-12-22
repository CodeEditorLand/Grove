//! # Types::Location: a location inside a resource
//!
//! ## Contract
//!
//! - `Location`: a resource `uri` and the `range` within it.
//! - `Location::new(<Uri>, <Range>) -> Self`: builds a location from the two
//!   fields.
//!
//! ## Limits
//!
//! - Treats `uri` as an opaque string; it does not parse or validate it.

use serde::{Deserialize, Serialize};

use crate::API::Types::Range::Range;

/// A location inside a resource.
#[derive(Debug, Clone, PartialEq, Eq, Hash, Serialize, Deserialize)]
pub struct Location {

	/// The resource identifier of this location
	pub uri:String,

	/// The document range
	pub range:Range,
}

impl Location {

	/// Create a new location
	pub fn new(uri:String, range:Range) -> Self { Self { range, uri } }
}
