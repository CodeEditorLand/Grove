//! # Types::DiagnosticRelatedInformation: Related diagnostic information
//!
//! ## What this is
//!
//! Related diagnostic information
//!
//! ## What it refuses
//!
//! - A second home: this type and its impls live in this file alone, so the
//!   definition cannot drift from a copy elsewhere in the facade.

use serde::{Deserialize, Serialize};

use crate::API::Types::Location::Location;

/// Related diagnostic information
#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct DiagnosticRelatedInformation {
	/// The location of this related diagnostic information
	pub location:Location,

	/// The message of this related diagnostic information
	pub message:String,
}
