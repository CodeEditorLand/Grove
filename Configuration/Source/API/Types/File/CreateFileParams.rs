//! # Types::File::CreateFileParams: parameters for user-initiated file creation
//!
//! ## Contract
//!
//! - `FileCreateFileParams`: the `files` list of created files/folders.
//! - `MUST` serialize `files` as an array of `FileCreate` values.
//!
//! ## Limits
//!
//! - Describes the result of a create operation; it does not perform the
//!   creation.

/// The parameters sent in notifications/requests for user-initiated creation of
/// files
#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct FileCreateFileParams {

	/// An array of all files/folders created in this operation
	pub files:Vec<FileCreate>,
}

use serde::{Deserialize, Serialize};

use crate::API::Types::File::FileCreate::FileFileCreate as FileCreate;
