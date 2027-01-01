//! # Binary::Main::Entry::Contract::ValidationResult: validation outcome
//!
//! ## Contract
//!
//! - `ContractValidationResult`: `is_valid` flag and validation error list.
//!
//! ## Limits
//!
//! - Result only; `ValidateExtension` owns the checks.

/// Validation result
#[derive(Debug, Clone)]
pub struct ContractValidationResult {
	/// Whether validation passed
	pub is_valid: bool,

	/// Validation errors
	pub errors: Vec<String>,
}

// Kind subject for one Grove extension validation result row.
Common::Define_Notice_Kind!(
	ValidationResultKind,
	"GroveValidationResult",
	ContractValidationResult,
	Columns = ["is_valid", "errors"]
);

/// Canonical Container row for one Grove extension validation result.
pub type ValidationResultRow = Common::Notice::Container<ValidationResultKind>;
