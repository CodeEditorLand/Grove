//! # Types::Geometry::Position::Default: the origin position
//!
//! ## Contract
//!
//! - `Default::default() -> Struct`: returns `Struct::zero()`.
//!
//! ## Limits
//!
//! - Delegates to `Zero::Struct::zero`.

use super::Struct;

impl Default for Struct {
	fn default() -> Self { Self::zero() }
}
