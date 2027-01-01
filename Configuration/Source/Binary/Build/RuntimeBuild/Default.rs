//! # Binary::Build::RuntimeBuild::Default: the unit builder
//!
//! ## Contract
//!
//! - `Default::default() -> Struct`: returns the unit `Struct`.
//!
//! ## Limits
//!
//! - Carries no state.

impl Default for BuildRuntimeBuild {

	fn default() -> Self { Self }
}

use super::BuildRuntimeBuild;
