//! # Host::Runtime::Activation::Engine::WildMatch: simple wildcard matching
//!
//! ## Contract
//!
//! - `Struct::new(<Pattern>) -> Self`: lowercases and stores the pattern.
//! - `Struct::matches(&self, <Text>) -> bool`: `*` matches anything; a leading
//!   `*` matches a suffix; a trailing `*` matches a prefix; otherwise exact
//!   match, all case-insensitive.
//! - Refuses an unmatched pattern: returns `false` (mechanism: `bool`).
//!
//! ## Limits
//!
//! - Only one leading or trailing `*` is interpreted; an interior `*` is
//!   literal.
//! - A pattern with both a leading and a trailing `*` is treated as a leading
//!   `*` suffix match, not a substring match.

pub(crate) mod Matches;

pub(crate) mod New;

/// Simple wildcard matching for flexible activation events
pub(crate) struct EngineWildMatch {

	/// Lowercased match pattern
	pub(super) pattern:String,
}
