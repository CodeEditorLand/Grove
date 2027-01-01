//! # Types::Geometry::Range: a range in a text document
//!
//! ## Contract
//!
//! - `GeometryRange`: an inclusive `start` and `end` `Position`.
//! - `Struct::new(<Start>, <End>) -> Self`: builds a range from the endpoints.
//! - `Struct::empty(<Position>) -> Self`: returns a range whose start and end
//!   are the position; `Default` uses `Position::zero()`.
//! - `Struct::contains(<Position>) -> bool`: reports whether the position lies
//!   between `start` and `end` inclusive.
//!
//! ## Limits
//!
//! - Does not reject a range whose `start` is after its `end`.

pub mod Contains;

pub mod Default;

pub mod Empty;

pub mod New;

/// A range in a text document
#[derive(Debug, Clone, Copy, PartialEq, Eq, Hash, Serialize, Deserialize)]
pub struct GeometryRange {
	/// The range's start position
	pub start: Position,

	/// The range's end position
	pub end: Position,
}

use serde::{Deserialize, Serialize};

use crate::API::Types::Geometry::Position::GeometryPosition as Position;
