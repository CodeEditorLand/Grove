//! # Host::Runtime::Activation::Engine::WildMatch::Matches: match against a pattern
//!
//! ## Contract
//!
//! - `Struct::matches(&self, <Text>) -> bool`: `*` matches anything; a leading
//!   `*` matches a suffix; a trailing `*` matches a prefix; otherwise exact
//!   match, all case-insensitive.
//! - Refuses an unmatched pattern: returns `false` (mechanism: `bool`).
//!
//! ## Limits
//!
//! - Only one leading or trailing `*` is interpreted; an interior `*` is
//!   literal.

impl EngineWildMatch {

	/// Returns whether `text` matches the stored pattern, case-insensitively.
	pub fn matches(&self, text:&str) -> bool {
		let text = text.to_lowercase();

		// Handle * wildcard
		if self.pattern == "*" {
			return true;
		}

		// Handle patterns starting with *
		if self.pattern.starts_with('*') {
			return text.ends_with(&self.pattern[1..]);
		}

		// Handle patterns ending with *
		if self.pattern.ends_with('*') {
			return text.starts_with(&self.pattern[..self.pattern.len() - 1]);
		}

		// Exact match
		self.pattern == text
	}
}

use super::EngineWildMatch;
