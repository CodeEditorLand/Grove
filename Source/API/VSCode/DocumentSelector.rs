//! # VSCode::DocumentSelector: a collection of document filters
//!
//! ## What this is
//!
//! The selector type a feature declares: a list of filters, any of which may
//! match. An empty list therefore selects nothing, and an empty filter selects
//! everything.
//!
//! ## What it refuses
//!
//! - A selector that cannot be empty: the alias is a plain `Vec`, so "select
//!   nothing" is expressed as an empty list rather than as a missing value.

use crate::API::VSCode::DocumentFilter::DocumentFilter;

/// Document selector type
pub type DocumentSelector = Vec<DocumentFilter>;
