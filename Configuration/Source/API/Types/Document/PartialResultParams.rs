//! # Types::Document::PartialResultParams: partial result token
//!
//! ## Contract
//!
//! - `DocumentPartialResultParams`: an optional `partial_result_token`.
//! - `MUST` serialize the token under `partialResultToken`.
//!
//! ## Limits
//!
//! - Does not interpret or verify the token.

/// Partial result token
#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct DocumentPartialResultParams {
	/// An optional token that a server can use to report partial results
	#[serde(rename = "partialResultToken")]
	pub partial_result_token: Option<String>,
}

use serde::{Deserialize, Serialize};
