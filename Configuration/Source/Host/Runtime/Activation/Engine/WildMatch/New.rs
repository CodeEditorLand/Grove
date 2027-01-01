//! # Host::Runtime::Activation::Engine::WildMatch::New: build a matcher
//!
//! ## Contract
//!
//! - `Struct::new(<Pattern>) -> Self`: lowercases and stores the pattern.
//!
//! ## Limits
//!
//! - Lowercases only; it does not validate the pattern.

impl EngineWildMatch {
	/// Creates a case-insensitive matcher for `pattern`.
	pub fn new(pattern: &str) -> Self {
		Self { pattern: pattern.to_lowercase() }
	}
}

use super::EngineWildMatch;
