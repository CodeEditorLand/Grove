//! # Types::CreateFileOptions: Options when creating a file
//!
//! ## What this is
//!
//! Options when creating a file
//!
//! ## What it refuses
//!
//! - A second home: this type and its impls live in this file alone, so the
//!   definition cannot drift from a copy elsewhere in the facade.

use serde::{Deserialize, Serialize};

/// Options when creating a file
#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct CreateFileOptions {
	/// Overwrite existing file
	#[serde(rename = "overwrite")]
	pub overwrite:Option<bool>,

	/// Ignore if exists
	#[serde(rename = "ignoreIfExists")]
	pub ignore_if_exists:Option<bool>,
}
