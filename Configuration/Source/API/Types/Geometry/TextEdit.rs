//! # Types::Geometry::TextEdit: a text change for a document range
//!
//! ## Contract
//!
//! - `GeometryTextEdit`: a `range` and its replacement `new_text`, serialized
//!   as `range` and `newText`.
//! - `Struct::new(<Range>, <NewText>) -> Self` and `Struct::replace(<Range>,
//!   <NewText>) -> Self`: replace the range's text.
//! - `MUST` serialize `new_text` as `newText` (mechanism: `#[serde(rename =
//!   "newText", alias = "new_text")]`).
//! - `Struct::delete(<Range>) -> Self`: replaces the range with an empty
//!   string.
//! - `Struct::insert(<Position>, <NewText>) -> Self`: inserts at the position
//!   via an empty range.
//!
//! ## Limits
//!
//! - Does not apply the edit or check that the range matches the document.
//! - Classification: external VSCode API DTO (serde `range`/`newText` wire
//!   shape) - boundary payload preserved verbatim, not a Container row.

pub mod Delete;

pub mod Insert;

pub mod New;

pub mod Replace;

/// A text change for a document range.
#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct GeometryTextEdit {
	/// The range of the text document to be manipulated
	pub range: Range,

	/// The new text for the provided range
	#[serde(rename = "newText", alias = "new_text")]
	pub new_text: String,
}

use serde::{Deserialize, Serialize};

use crate::API::Types::Geometry::{
	Position::GeometryPosition as Position,
	Range::GeometryRange as Range,
};
