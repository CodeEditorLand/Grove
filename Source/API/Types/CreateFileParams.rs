//! # Types::CreateFileParams: The parameters sent in notifications/requests for user-initiated creation of
//!
//! ## What this is
//!
//! The parameters sent in notifications/requests for user-initiated creation of
//!
//! ## What it refuses
//!
//! - A second home: this type and its impls live in this file alone, so the
//!   definition cannot drift from a copy elsewhere in the facade.

use serde::{Deserialize, Serialize};

use crate::API::Types::CreateFileParams::CreateFileParams;

/// The parameters sent in notifications/requests for user-initiated creation of
/// files
#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct CreateFileParams {
	/// An array of all files/folders created in this operation
	pub files:Vec<FileCreate>,
}
