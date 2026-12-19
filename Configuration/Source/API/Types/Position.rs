//! # Types::Position: position in a text document
//!
//! ## Contract
//!
//! - `Position`: a zero-based `line` and `character` pair ordered
//!   lexicographically by line then character.
//! - `Position::new(<Line>, <Character>) -> Self`: builds the pair.
//! - `Position::zero() -> Self`: returns line 0, character 0; `Default` uses
//!   it.
//! - `Position::FromLineColumn(<Line>, <Column>) -> Self`: converts 1-based
//!   line and column to zero-based, saturating at 0.
//!
//! ## Limits
//!
//! - Stores raw coordinates only; it does not resolve them against a document
//!   or a line ending convention.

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
	pub fn new(line:u32, character:u32) -> Self { Self { character, line } }

	/// Position at line 0, character 0
	pub fn zero() -> Self { Self { character:0, line:0 } }

	/// Create a position from a line and column (1-based to 0-based)
	pub fn FromLineColumn(line:u32, column:u32) -> Self {
		Self { character:column.saturating_sub(1), line:line.saturating_sub(1) }
	}
}

impl Default for Position {
	fn default() -> Self { Self::zero() }
}
