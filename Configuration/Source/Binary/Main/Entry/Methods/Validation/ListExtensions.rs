//! # Binary::Main::Entry::Methods::Validation::ListExtensions: List discovered extensions with name, version and path
//!
//! ## Contract
//!
//! - List discovered extensions with name, version and path.
//!
//! ## Limits
//!
//! - See the item contract below for details.

impl MainEntryRow {
	/// List discovered extensions with name, version and path.
	pub async fn ListExtensions(
		detailed: bool,
	) -> Result<Vec<BinaryExtensionInfoRow>> {
		dev_log!("extensions", "Listing extensions");

		let manager = crate::Host::Extension::ExtensionManager::ExtensionExtensionManager::new(
			Arc::new(
				crate::WASM::Engine::Runtime::EngineRuntime::new(
					crate::WASM::Engine::Runtime::Contract::WASMConfig::WASMConfiguration::default(),
				)
				.await
				.context("Failed to create WASM runtime")?,
			),

			crate::Host::Configuration::Config::ConfigurationConfiguration::default(),
		);

		let mut Out: Vec<BinaryExtensionInfoRow> = Vec::new();

		for Path in manager.DiscoverExtensions().await? {
			let Manifest = Path.join("package.json");

			let Ok(Text) = Hosted::File::Reads::Read::Fn(&Manifest) else {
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

			Out.push(BinaryExtensionInfoRow::From_Body(
				Name.clone(),
				ExtensionInfo {
					is_active: false,
					name: Name,
					path: Path,
					version: Version,
				},
			));
		}

		Ok(Out)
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
				Contract::ExtensionInfo::{
					BinaryExtensionInfoRow,
					ContractExtensionInfoRow as ExtensionInfo,
				},
				MainEntryRow,
			},
		},
	},
	Transport::Strategy::Transport::StrategyTransport as Transport,
	dev_log,
};
