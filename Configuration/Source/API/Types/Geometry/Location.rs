//! # Types::Geometry::Location: a location inside a resource
//!
//! ## Contract
//!
//! - `GeometryLocation`: a resource `uri` and the `range` within it.
//! - `Struct::new(<URI>, <Range>) -> Self`: builds a location from the two
//!   fields.
//!
//! ## Limits
//!
//! - Treats `uri` as an opaque string; it does not parse or validate it.

pub mod New;

/// A location inside a resource.
#[derive(Debug, Clone, PartialEq, Eq, Hash, Serialize, Deserialize)]
pub struct GeometryLocation {
	/// The resource identifier of this location
	pub uri: String,

	/// The document range
	pub range: Range,
}

use serde::{Deserialize, Serialize};

use crate::API::Types::Geometry::Range::GeometryRange as Range;
