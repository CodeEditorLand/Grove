//! # Types::Geometry::Position: position in a text document
//!
//! ## Contract
//!
//! - `GeometryPosition`: a zero-based `line` and `character` pair ordered
//!   lexicographically by line then character.
//! - `Struct::new(<Line>, <Character>) -> Self`: builds the pair.
//! - `Struct::zero() -> Self`: returns line 0, character 0; `Default` uses it.
//! - `Struct::FromLineColumn(<Line>, <Column>) -> Self`: converts 1-based line
//!   and column to zero-based, saturating at 0.
//!
//! ## Limits
//!
//! - Stores raw coordinates only; it does not resolve them against a document
//!   or a line ending convention.

pub mod Default;

pub mod FromLineColumn;

pub mod New;

pub mod Zero;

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
pub struct GeometryPosition {
	/// Line position in a document (0-based)
	pub line: u32,

	/// Character offset on a line in a document (0-based)
	pub character: u32,
}

use serde::{Deserialize, Serialize};
