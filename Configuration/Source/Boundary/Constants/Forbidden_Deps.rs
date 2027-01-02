//! # LibraryGrove::Boundary::Constants::Forbidden_Deps: forbidden dependency table
//!
//! ## Contract
//!
//! - `Const`: the research/driver crates a product Element must never depend
//!   on, borrowed from `Common::Boundary::FORBIDDEN_DEPS`.
//!
//! ## Limits
//!
//! - Read-only table; the owner is `Common::Boundary`.

/// Research/driver crates a product Element must never depend on.
pub const Const: &'static [&str] = Common::Boundary::FORBIDDEN_DEPS;
