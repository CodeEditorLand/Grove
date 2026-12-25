//! # LibraryGrove::Boundary::Scan: product-plane text and manifest scans
//!
//! ## Contract
//!
//! - `Scan_Text::Fn(Text) -> Vec<(usize, &'static str)>`: line-numbered hits of
//!   a forbidden token in code lines; `//` comments are not facts.
//! - `Deps_Of::Fn(Manifest) -> Vec<String>`: forbidden dependency names
//!   declared in a Cargo manifest.
//! - `Facades_Of::Fn(Text) -> Vec<(usize, String)>`: `pub use` facade lines
//!   found in product source, line-numbered.
//! - `MUST` borrow the rules from `Common::Boundary`; no local copy.
//!
//! ## Limits
//!
//! - Scans text, not a Rust AST; `//` comments outside string and char literals
//!   are stripped.
//! - Nothing at this level: declaration file; the children own each scan.

pub mod Deps_Of;

pub mod Facades_Of;

pub mod Scan_Text;
