//! # Types::File::FileCreate: information to create a file
//!
//! ## Contract
//!
//! - `FileFileCreate`: a `uri` and optional `CreateFileOptions`.
//! - `MUST` serialize the options field under `options`.
//!
//! ## Limits
//!
//! - Holds no file content or edit operations.

/// Information to create a file.
#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct FileFileCreate {
	/// A file or folder uri
	pub uri: String,

	/// Additional options
	#[serde(rename = "options")]
	pub options: Option<CreateFileOptions>,
}

use serde::{Deserialize, Serialize};

use crate::API::Types::File::CreateFileOptions::FileCreateFileOptions as CreateFileOptions;
