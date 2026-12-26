//! # Binary::Main::Entry::Contract::ValidationResult: validation outcome
//!
//! ## Contract
//!
//! - `Struct`: `is_valid` flag and validation error list.
//!
//! ## Limits
//!
//! - Result only; `ValidateExtension` owns the checks.

/// Validation result
#[derive(Debug, Clone)]
pub struct Struct {

	/// Whether validation passed
	pub is_valid:bool,

	/// Validation errors
	pub errors:Vec<String>,
}
