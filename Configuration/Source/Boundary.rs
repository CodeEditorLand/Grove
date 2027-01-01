//! # LibraryGrove::Boundary: the product-plane boundary gate
//!
//! ## Contract
//!
//! - Delegates every rule to `Common::Boundary`: `FORBIDDEN_TOKENS`,
//!   `FORBIDDEN_DEPS`, `Scan_Text`, `Deps_Of`, `Facades_Of`, `Summary`,
//!   `Report` and `Check`.
//! - `Constants::Forbidden_Tokens::Const` / `Constants::Forbidden_Deps::Const`:
//!   the forbidden token and dependency tables borrowed from
//!   `Common::Boundary`.
//! - `Scan::Scan_Text::Fn`, `Scan::Deps_Of::Fn`, `Scan::Facades_Of::Fn`: the
//!   text and manifest scanners delegated to `Common::Boundary`.
//! - `Summary::BoundarySummaryType`: the report type borrowed from
//!   `Common::Boundary`.
//! - `Report::Fn(GroveRoot)` scans the Grove tree without the silent-null scan
//!   (Grove has no `Store` dependency); `Check::Fn(GroveRoot)` refuses as
//!   `grove_boundary refused: <detail>`.
//! - `MUST NOT` read a source key to decide.
//!
//! ## Limits
//!
//! - Scans text, not a Rust AST; `//` comments outside string and char literals
//!   are stripped.
//! - Grove does not depend on `Store`, so `Silent` is always `0`.
//! - Grove has no generated tree; the gate does not read Water ledgers.
//!
//! ## Hierarchy
//!
//! - `Check`: the hard gate.
//! - `Constants`: the forbidden token/dependency tables.
//! - `Report`: the tree scan.
//! - `Scan`: `Scan_Text`, `Deps_Of`, `Facades_Of`.
//! - `Summary`: the report type alias.

pub mod Check;

pub mod Constants;

pub mod Report;

pub mod Scan;

pub mod Summary;
