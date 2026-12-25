//! # LibraryGrove::Boundary::Constants: forbidden token and dependency tables
//!
//! ## Contract
//!
//! - `Forbidden_Tokens::Const`: research/driver artifacts the product plane
//!   must never reference.
//! - `Forbidden_Deps::Const`: research/driver crates a product Element must
//!   never depend on.
//! - `MUST` borrow both tables from `Common::Boundary`; no local copy.
//!
//! ## Limits
//!
//! - Nothing at this level: declaration file; each child owns one table.

pub mod Forbidden_Deps;

pub mod Forbidden_Tokens;
