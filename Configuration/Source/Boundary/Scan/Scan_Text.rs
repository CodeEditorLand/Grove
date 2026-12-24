//! # LibraryGrove::Boundary::Scan::Scan_Text: forbidden token scan
//!
//! ## Contract
//!
//! - `Fn(Text) -> Vec<(usize, &'static str)>`: line-numbered hits of a
//!   forbidden token in code lines, delegated to
//!   `Common::Boundary::Scan_Text`.
//!
//! ## Limits
//!
//! - Scans text, not a Rust AST; `//` comments outside string and char
//!   literals are stripped.

/// Line-numbered hits of a forbidden token in code lines.
pub fn Fn(Text:&str) -> Vec<(usize, &'static str)> {
	Common::Boundary::Scan_Text(Text)
}
