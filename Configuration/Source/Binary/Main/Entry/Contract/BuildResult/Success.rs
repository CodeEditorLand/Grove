//! # Binary::Main::Entry::Contract::BuildResult::Success: build success predicate
//!
//! ## Contract
//!
//! - `Struct::success(&self) -> bool`: returns the success flag.
//!
//! ## Limits
//!
//! - Predicate only.

use super::Struct;

impl Struct {
	/// Check if build succeeded
	pub fn success(&self) -> bool { self.success }
}
