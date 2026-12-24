//! # LibraryGrove::Boundary::Scan::Deps_Of: forbidden dependency scan
//!
//! ## Contract
//!
//! - `Fn(Manifest) -> Vec<String>`: forbidden dependency names declared in a
//!   Cargo manifest, delegated to `Common::Boundary::Deps_Of`.
//!
//! ## Limits
//!
//! - Parses the manifest text only; does not resolve the dependency graph.

/// Forbidden dependency names declared in a Cargo manifest.
pub fn Fn(Manifest:&str) -> Vec<String> {
	Common::Boundary::Deps_Of(Manifest)
}
