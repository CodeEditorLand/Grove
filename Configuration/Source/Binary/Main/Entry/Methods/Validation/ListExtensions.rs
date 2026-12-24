//! # Binary::Main::Entry::Methods::Validation::ListExtensions: List discovered extensions with name, version and path
//!
//! ## Contract
//!
//! - List discovered extensions with name, version and path.
//!
//! ## Limits
//!
//! - See the item contract below for details.

use crate::Binary::Main::Entry::Struct;

use crate::Binary::Main::Entry::Contract::ExtensionInfo::Struct as ExtensionInfo;

use std::{path::PathBuf, sync::Arc};

use anyhow::{Context, Result};

use crate::{
	Binary::{
		Build::RuntimeBuild::Struct as RuntimeBuild,
		Main::CLIArgs::Struct as CLIArgs,
	},
	Transport::Strategy::Transport::Enum as Transport,
	dev_log,
};

impl Struct {
	/// List discovered extensions with name, version and path.
	pub async fn ListExtensions(detailed:bool) -> Result<Vec<ExtensionInfo>> {
		dev_log!("extensions", "Listing extensions");

		let manager = crate::Host::Extension::ExtensionManager::Struct::new(
			Arc::new(
				crate::WASM::Engine::Runtime::Struct::new(
					crate::WASM::Engine::Runtime::Contract::WASMConfig::Struct::default(),
				)
				.await
				.context("Failed to create WASM runtime")?,
			),
			crate::Host::Configuration::Config::Struct::default(),
		);

		let mut Out:Vec<ExtensionInfo> = Vec::new();

		for Path in manager.DiscoverExtensions().await? {
			let Manifest = Path.join("package.json");

			let Ok(Text) = std::fs::read_to_string(&Manifest) else {
				continue;
			};

			let Ok(JSON) = serde_json::from_str::<serde_json::Value>(&Text)
			else {
				continue;
			};

			let Name = JSON
				.get("name")
				.and_then(serde_json::Value::as_str)
				.unwrap_or_default()
				.to_string();

			let Version = JSON
				.get("version")
				.and_then(serde_json::Value::as_str)
				.unwrap_or_default()
				.to_string();

			if detailed {
				dev_log!(
					"extensions",
					"Extension: {}@{} ({})",
					Name,
					Version,
					Path.display()
				);
			}

			Out.push(ExtensionInfo {
				is_active:false,
				name:Name,
				path:Path,
				version:Version,
			});
		}

		Ok(Out)
	}

	/// Create transport based on arguments
	///
	/// Async because the WASM arm builds a `WASMRuntime` on the ambient
}
