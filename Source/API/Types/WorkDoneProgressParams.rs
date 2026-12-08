//! # Types::WorkDoneProgressParams: Work done progress params
//!
//! ## What this is
//!
//! Work done progress params
//!
//! ## What it refuses
//!
//! - A second home: this type and its impls live in this file alone, so the
//!   definition cannot drift from a copy elsewhere in the facade.

use serde::{Deserialize, Serialize};

/// Work done progress params
#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct WorkDoneProgressParams {
	/// An optional token that a server can use to report work done progress
	#[serde(rename = "workDoneToken")]
	pub work_done_token:Option<String>,
}
