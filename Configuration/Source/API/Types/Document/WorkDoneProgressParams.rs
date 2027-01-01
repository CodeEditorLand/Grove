//! # Types::Document::WorkDoneProgressParams: work done progress params
//!
//! ## Contract
//!
//! - `DocumentWorkDoneProgressParams`: an optional `work_done_token`.
//! - `MUST` serialize the token under `workDoneToken`.
//!
//! ## Limits
//!
//! - Does not interpret or verify the token.

/// Work done progress params
#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct DocumentWorkDoneProgressParams {

	/// An optional token that a server can use to report work done progress
	#[serde(rename = "workDoneToken")]
	pub work_done_token:Option<String>,
}

use serde::{Deserialize, Serialize};
