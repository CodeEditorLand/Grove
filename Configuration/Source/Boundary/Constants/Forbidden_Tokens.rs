//! # LibraryGrove::Boundary::Constants::Forbidden_Tokens: forbidden token table
//!
//! ## Contract
//!
//! - `Const`: the research/driver artifacts the product plane must never
//!   reference, borrowed from `Common::Boundary::FORBIDDEN_TOKENS`.
//!
//! ## Limits
//!
//! - Read-only table; the owner is `Common::Boundary`.

/// Research/driver artifacts the product plane must never reference.
pub const Const: [&str; 8] = Common::Boundary::FORBIDDEN_TOKENS;
