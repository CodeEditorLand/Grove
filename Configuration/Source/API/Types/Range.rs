//! # Types::Range: a range in a text document
//!
//! ## Contract
//!
//! - `Range`: an inclusive `start` and `end` `Position`.
//! - `Range::new(<Start>, <End>) -> Self`: builds a range from the endpoints.
//! - `Range::empty(<Position>) -> Self`: returns a range whose start and end
//!   are the position; `Default` uses `Position::zero()`.
//! - `Range::contains(<Position>) -> bool`: reports whether the position lies
//!   between `start` and `end` inclusive.
//!
//! ## Limits
//!
//! - Does not reject a range whose `start` is after its `end`.

use serde::{Deserialize, Serialize};

use crate::API::Types::Position::Position;

/// A range in a text document
#[derive(Debug, Clone, Copy, PartialEq, Eq, Hash, Serialize, Deserialize)]
pub struct Range {

	/// The range's start position
	pub start:Position,

	/// The range's end position
	pub end:Position,
}

impl Range {

	/// Create a new range
	pub fn new(start:Position, end:Position) -> Self { Self { end, start } }

	/// Create a range covering a single position
	pub fn empty(position:Position) -> Self {
		Self { end:position, start:position }
	}

	/// Check if the position is in this range
	pub fn contains(&self, position:Position) -> bool {
		position >= self.start && position <= self.end
	}
}

impl Default for Range {

	fn default() -> Self { Self::empty(Position::zero()) }
}
