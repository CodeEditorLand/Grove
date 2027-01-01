//! # Types::Geometry::Position::Zero: the origin position
//!
//! ## Contract
//!
//! - `Struct::zero() -> Self`: returns line 0, character 0.
//!
//! ## Limits
//!
//! - The origin is fixed; it does not depend on any document.

impl GeometryPosition {
	/// Position at line 0, character 0
	pub fn zero() -> Self { Self { character: 0, line: 0 } }
}

use super::GeometryPosition;
