//! # Types::Geometry::Range::Default: the empty range at the origin
//!
//! ## Contract
//!
//! - `Default::default() -> Struct`: returns `Struct::empty(Position::zero())`.
//!
//! ## Limits
//!
//! - Delegates to `Empty::Struct::empty` and `Zero::Struct::zero`.

impl Default for Struct {

	fn default() -> Self { Self::empty(Position::zero()) }
}

use super::Struct;

use crate::API::Types::Geometry::Position::Struct as Position;
