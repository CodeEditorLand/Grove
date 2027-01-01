//! # Binary::Main::Entry::Methods::Validation::ValidateExtension: Validate an extension manifest at `path`
//!
//! ## Contract
//!
//! - Validate an extension manifest at `path`.
//!
//! ## Limits
//!
//! - See the item contract below for details.

impl MainEntryRow {
	/// Validate an extension manifest at `path`.
	pub async fn ValidateExtension(
		path: &PathBuf,

		detailed: bool,
	) -> Result<ValidationResultRow> {
		dev_log!("extensions", "Validating extension at: {:?}", path);

		// Check if path exists
		if !path.exists() {
			return Ok(ValidationResultRow::From_Body(
				String::from("invalid"),
				ValidationResult {
					errors: vec![format!("Path does not exist: {:?}", path)],
					is_valid: false,
				},
			));
		}

		let mut errors = Vec::new();

		// Parse package.json
		let package_json_path = path.join("package.json");

		if package_json_path.exists() {
			match tokio::fs::read_to_string(&package_json_path).await {
				Ok(content) => {
					match serde_json::from_str::<serde_json::Value>(&content) {
						Ok(_) => {
							dev_log!("extensions", "Valid package.json found");
						},

						Err(e) => {
							errors.push(format!("Invalid package.json: {}", e));
						},
					}
				},

				Err(e) => {
					errors.push(format!("Failed to read package.json: {}", e));
				},
			}
		} else {
			errors.push("package.json not found".to_string());
		}

		let is_valid = errors.is_empty();

		if detailed && !errors.is_empty() {
			for error in &errors {
				dev_log!("extensions", "Validation error: {}", error);
			}
		}

		let ID = if is_valid { "valid" } else { "invalid" };

		Ok(ValidationResultRow::From_Body(
			String::from(ID),
			ValidationResult { errors, is_valid },
		))
	}
}

use std::{path::PathBuf, sync::Arc};

use anyhow::{Context, Result};

use crate::{
	Binary::{
		Build::RuntimeBuild::BuildRuntimeBuild as RuntimeBuild,
		Main::{
			CLIArgs::CLIArgument as CLIArgs,
			Entry::{
				Contract::ValidationResult::{
					ContractValidationResult as ValidationResult,
					ValidationResultRow,
				},
				MainEntryRow,
			},
		},
	},
	Transport::Strategy::Transport::StrategyTransport as Transport,
	dev_log,
};
