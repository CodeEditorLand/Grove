//! # LibraryGrove::Boundary::Check: hard boundary gate
//!
//! ## Contract
//!
//! - `Fn(GroveRoot) -> Result<String, String>`: delegates to
//!   `Common::Boundary::Check_Named(GroveRoot, "grove", false)` and refuses as
//!   `grove_boundary refused: <detail>`.
//!
//! ## Limits
//!
//! - Grove has no `Store` dependency, so the silent-null scan is disabled.

/// Hard boundary gate: returns the exact counts when green, refuses otherwise.
pub fn Fn(GroveRoot:&Path) -> Result<String, String> {

	Common::Boundary::Check_Named(GroveRoot, "grove", false)
}

use std::path::Path;
