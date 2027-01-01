//! # LibraryGrove::Boundary::Summary: product-plane boundary report type
//!
//! ## Contract
//!
//! - `BoundarySummaryType`: the report type borrowed from
//!   `Common::Boundary::Summary`.
//!
//! ## Limits
//!
//! - Alias only; `Common::Boundary` owns the fields and `Passed`/`Detail`.

/// Product-plane boundary report.
pub type BoundarySummaryType = Common::Boundary::Summary;
