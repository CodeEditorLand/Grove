//! # Types::File::CreateFileOptions: options when creating a file
//!
//! ## Contract
//!
//! - `FileCreateFileOptions`: optional `overwrite` and `ignore_if_exists` flags
//!   for file creation.
//! - `MUST` serialize the flags under `overwrite` and `ignoreIfExists`.
//!
//! ## Limits
//!
//! - Carries no content or mode; only the two boolean options.

/// Options when creating a file
#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct FileCreateFileOptions {
	/// Overwrite existing file
	#[serde(rename = "overwrite")]
	pub overwrite: Option<bool>,

	/// Ignore if exists
	#[serde(rename = "ignoreIfExists")]
	pub ignore_if_exists: Option<bool>,
}

use serde::{Deserialize, Serialize};
