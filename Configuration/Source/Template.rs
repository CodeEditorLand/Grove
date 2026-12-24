//! # Template: Grove's local lexeme
//!
//! ## Contract
//!
//! - Declares the local `G` lexeme with `L! { local G }`, the name Grove call
//!   sites use for the shared Factory shapes.
//! - `MUST NOT` declare crate-specific shapes; every shape comes from the
//!   shared Factory lexicon.
//!
//! ## Limits
//!
//! - Holds only the `G` local declaration; the shared lexicon owns every atom
//!   and shape.
//!
//! Because: one local declaration keeps `G!` stable at Grove call sites while
//! the shared lexicon owns the shapes.

L! {
	local G
}

use Lexeme::L;
