//! # LibraryGrove::Boundary::Report: product-plane boundary report
//!
//! ## Contract
//!
//! - `Fn(GroveRoot) -> Result<Summary::BoundarySummaryType, String>`: scans the Grove tree
//!   through `Common::Boundary::Report_With(GroveRoot, false)` (no silent-null
//!   scan).
//!
//! ## Limits
//!
//! - Scans text, not a Rust AST; `//` comments outside string and char literals
//!   are stripped.

/// Builds the boundary report for `GroveRoot`.
pub fn Fn(GroveRoot:&Path) -> Result<Summary, String> {

	Common::Boundary::Report_With(GroveRoot, false)
}

use std::path::Path;

use super::Summary::BoundarySummaryType as Summary;
