//! # LibraryGrove::Boundary::Scan::Facades_Of: pub use facade scan
//!
//! ## Contract
//!
//! - `Fn(Text) -> Vec<(usize, String)>`: `pub use` facade lines found in
//!   product source, line-numbered, delegated to
//!   `Common::Boundary::Facades_Of`.
//!
//! ## Limits
//!
//! - Scans text only; does not resolve re-exports.

/// `pub use` facade lines found in product source, line-numbered.
pub fn Fn(Text:&str) -> Vec<(usize, String)> {

	Common::Boundary::Facades_Of(Text)
}
