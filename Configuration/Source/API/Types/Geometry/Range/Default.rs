//! # Types::Geometry::Range::Default: the empty range at the origin
//!
//! ## Contract
//!
//! - `Default::default() -> Struct`: returns `Struct::empty(Position::zero())`.
//!
//! ## Limits
//!
//! - Delegates to `Empty::ProviderEmpty::empty` and `Zero::Struct::zero`.

impl Default for GeometryRange {

	fn default() -> Self { Self::empty(Position::zero()) }
}

use super::GeometryRange;

use crate::API::Types::Geometry::Position::GeometryPosition as Position;
