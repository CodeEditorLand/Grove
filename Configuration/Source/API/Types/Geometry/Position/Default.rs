//! # Types::Geometry::Position::Default: the origin position
//!
//! ## Contract
//!
//! - `Default::default() -> Struct`: returns `Struct::zero()`.
//!
//! ## Limits
//!
//! - Delegates to `Zero::Struct::zero`.

impl Default for GeometryPosition {

	fn default() -> Self { Self::zero() }
}

use super::GeometryPosition;
