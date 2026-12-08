//! # Types::PartialResultParams: Partial result token
//!
//! ## What this is
//!
//! Partial result token
//!
//! ## What it refuses
//!
//! - A second home: this type and its impls live in this file alone, so the
//!   definition cannot drift from a copy elsewhere in the facade.

use serde::{Deserialize, Serialize};

/// Partial result token
#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct PartialResultParams {
	/// An optional token that a server can use to report partial results
	#[serde(rename = "partialResultToken")]
	pub partial_result_token:Option<String>,
}
