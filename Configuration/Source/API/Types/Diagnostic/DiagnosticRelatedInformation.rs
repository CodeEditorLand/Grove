//! # Types::Diagnostic::DiagnosticRelatedInformation: related diagnostic information
//!
//! ## Contract
//!
//! - `DiagnosticDiagnosticRelatedInformation`: a related `location` paired with
//!   its `message`.
//!
//! ## Limits
//!
//! - Carries no severity or code of its own.

/// Related diagnostic information
#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct DiagnosticDiagnosticRelatedInformation {
	/// The location of this related diagnostic information
	pub location: Location,

	/// The message of this related diagnostic information
	pub message: String,
}

use serde::{Deserialize, Serialize};

use crate::API::Types::Geometry::Location::GeometryLocation as Location;
