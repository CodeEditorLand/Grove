//! # Binary::Build::RuntimeBuild::Default: the unit builder
//!
//! ## Contract
//!
//! - `Default::default() -> Struct`: returns the unit `Struct`.
//!
//! ## Limits
//!
//! - Carries no state.

use super::Struct;

impl Default for Struct {
	fn default() -> Self { Self }
}
