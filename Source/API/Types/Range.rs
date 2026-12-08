//! # Types::Range: A range in a text document
//!
//! ## What this is
//!
//! A range in a text document
//!
//! ## What it refuses
//!
//! - A second home: this type and its impls live in this file alone, so the
//!   definition cannot drift from a copy elsewhere in the facade.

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
	pub fn new(start:Position, end:Position) -> Self { Self { start, end } }

	/// Create a range covering a single position
	pub fn empty(position:Position) -> Self {
		Self { start:position, end:position }
	}

	/// Check if the position is in this range
	pub fn contains(&self, position:Position) -> bool {
		position >= self.start && position <= self.end
	}
}

impl Default for Range {
	fn default() -> Self { Self::empty(Position::zero()) }
}
