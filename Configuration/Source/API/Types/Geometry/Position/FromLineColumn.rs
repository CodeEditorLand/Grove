//! # Types::Geometry::Position::FromLineColumn: 1-based to 0-based conversion
//!
//! ## Contract
//!
//! - `Struct::FromLineColumn(<Line>, <Column>) -> Self`: converts 1-based line
//!   and column to zero-based, saturating at 0.
//!
//! ## Limits
//!
//! - Saturates at 0; a 0 input does not underflow.

impl GeometryPosition {
	/// Create a position from a line and column (1-based to 0-based)
	pub fn FromLineColumn(line: u32, column: u32) -> Self {
		Self {
			character: column.saturating_sub(1),

			line: line.saturating_sub(1),
		}
	}
}

use super::GeometryPosition;
