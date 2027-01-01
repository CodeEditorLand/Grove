//! # Host::Extension::ExtensionManager::Methods::Parsing::DetermineExtensionType: Determine extension type
//!
//! ## Contract
//!
//! - Determine extension type.
//!
//! ## Limits
//!
//! - See the item contract below for details.

impl ExtensionExtensionManager {

	/// Determine extension type
	pub(in crate::Host::Extension::ExtensionManager) fn DetermineExtensionType(
		&self,

		path:&Path,

		manifest:&serde_json::Value,
	) -> Result<ExtensionType> {
		// Check for WASM file
		let wasm_path = path.join("extension.wasm");

		if wasm_path.exists() {
			return Ok(ExtensionType::WASM);
		}

		// Check for Rust project
		let cargo_path = path.join("Cargo.toml");

		if cargo_path.exists() {
			return Ok(ExtensionType::Native);
		}

		// Check for JavaScript/TypeScript
		let main = G!(manifest |> Key("main") |> Texted);

		match main {
			Some(main) => {
				if path.join(main).exists()

					&& (main.ends_with(".js") || main.ends_with(".ts"))

				{
					return Ok(ExtensionType::JavaScript);
				}
			},

			None => {},
		}

		Ok(ExtensionType::Unknown)
	}
}

use std::{
	path::{Path, PathBuf},
	sync::Arc,
};

use anyhow::{Context, Result};

use serde::{Deserialize, Serialize};

use tokio::sync::RwLock;

use crate::{
	Host::{
		Configuration::Config::ConfigurationConfiguration as HostConfig,
		Extension::ExtensionManager::{
			Contract::ExtensionType::ContractExtensionType as ExtensionType,
			ExtensionExtensionManager,
		},
	},
	WASM::Engine::Runtime::EngineRuntime as WASMRuntime,
	dev_log,
};
