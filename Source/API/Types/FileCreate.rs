//! # Types::Struct: Information to create a file.
//!
//! ## What this is
//!
//! Information to create a file.
//!
//! ## What it refuses
//!
//! - A second home: this type and its impls live in this file alone, so the
//!   definition cannot drift from a copy elsewhere in the facade.

use serde::{Deserialize, Serialize};

use crate::API::Types::CreateFileOptions::Struct as CreateFileOptions;

/// Information to create a file.
#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct Struct {
	/// A file or folder uri
	pub uri:String,

	/// Additional options
	#[serde(rename = "options")]
	pub options:Option<CreateFileOptions>,
}
