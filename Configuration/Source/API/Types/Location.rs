//! # Types::Location: A location inside a resource.
//!
//! ## What this is
//!
//! A location inside a resource.
//!
//! ## What it refuses
//!
//! - A second home: this type and its impls live in this file alone, so the
//!   definition cannot drift from a copy elsewhere in the facade.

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
	pub fn new(uri:String, range:Range) -> Self { Self { uri, range } }
}
