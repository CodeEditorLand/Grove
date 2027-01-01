//! # VSCode::Contract::DocumentSelector: a collection of document filters
//!
//! ## Contract
//!
//! - `ContractDocumentSelector`: a `Vec` of `DocumentFilter`s; a consumer matches when any filter
//!   matches.
//!
//! ## Limits
//!
//! - Does not match documents itself and does not reject an empty list; an
//!   empty list is a valid selector.

/// A list of document filters, any of which may match.
pub type ContractDocumentSelector = Vec<DocumentFilter>;

use crate::API::VSCode::Contract::DocumentFilter::ContractDocumentFilter as DocumentFilter;
