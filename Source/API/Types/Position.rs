//! # Types::Position: Position in a text document
//!
//! ## What this is
//!
//! Position in a text document
//!
//! ## What it refuses
//!
//! - A second home: this type and its impls live in this file alone, so the
//!   definition cannot drift from a copy elsewhere in the facade.

use serde::{Deserialize, Serialize};

/// Position in a text document
#[derive(
	Debug,
	Clone,
	Copy,
	PartialEq,
	Eq,
	PartialOrd,
	Ord,
	Hash,
	Serialize,
	Deserialize,
)]
pub struct Position {
	/// Line position in a document (0-based)
	pub line:u32,

	/// Character offset on a line in a document (0-based)
	pub character:u32,
}

impl Position {
	/// Create a new position
	pub fn new(line:u32, character:u32) -> Self { Self { line, character } }

	/// Position at line 0, character 0
	pub fn zero() -> Self { Self { line:0, character:0 } }

	/// Create a position from a line and column (1-based to 0-based)
	pub fn from_line_column(line:u32, column:u32) -> Self {
		Self { line:line.saturating_sub(1), character:column.saturating_sub(1) }
	}
}

impl Default for Position {
	fn default() -> Self { Self::zero() }
}
