//! # Template: Grove's local lexeme
//!
//! ## What this is
//!
//! Grove's local `G!` lexeme declaration; Grove has no crate-specific shapes
//! and inherits the shared Factory lexicon through `L! { local G }`.
//!
//! ## Why it exists
//!
//! The crate's call sites read `G!(...)` for the shared shapes; one local
//! declaration keeps that name stable while the shared lexicon owns every
//! atom and shape.
//!
//! ## What it refuses
//!
//! - Crate-specific shapes: none are declared here; unknown lexemes fall back
//!   to the shared Factory lexicon.

use FactoryMacro::L;

L! {
	local G
}
