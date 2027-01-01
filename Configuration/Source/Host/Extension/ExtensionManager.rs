//! # Host::Extension::ExtensionManager: extension discovery and lifecycle
//!
//! ## Contract
//!
//! - `Methods::Construction::New(<WASMRuntime>, <Config>) -> Self`: starts with
//!   an empty extension map and zeroed stats.
//! - `Methods::Lifecycle::LoadExtension(<Path>) -> Result<String>`: requires an
//!   existing path, reads `package.json` or `manifest.json`, derives the id
//!   from `publisher.name`, and returns the existing id unchanged when already
//!   loaded.
//! - `LoadExtension` refuses a missing path, missing manifest, unparsable JSON
//!   or missing `publisher`/`name` (mechanism: `Result` with context).
//! - `Methods::Lifecycle::UpdateState(<ExtensionID>, <State>) -> Result<()>`:
//!   refuses an unknown id (mechanism: `Result`); increments `total_activated`
//!   or `total_deactivated` for the matching state.
//! - `Methods::Discovery::DiscoverExtensions() -> Result<Vec<PathBuf>>`:
//!   expands `~` in configured paths and returns directories holding
//!   `package.json` or `manifest.json`, sorted by path within each configured
//!   root; per-path failures are logged and skipped.
//! - `MUST` keep `Methods::Discovery::ParseManifest` async so reads use the
//!   caller's tokio reactor.
//!
//! ## Limits
//!
//! - `UnloadExtension` refuses an unknown id and decrements
//!   `stats.total_loaded` for the removed entry.
//! - `DiscoverInPath` returns an empty list for a missing directory.
//! - `ExtensionStats::total_activation_time_ms` is incremented by
//!   `RecordActivationTime`, called from `ActivationEngine`.
//! - `DetermineExtensionType` classifies WASM by `extension.wasm`, Native by
//!   `Cargo.toml` and JavaScript by an existing `.js`/`.ts` `main`; anything
//!   else is `Unknown`.
//! - Nothing at this level: declaration file; each category owns its items'
//!   contracts.
//!
//! ## Hierarchy
//!
//! - `Contract`: `ExtensionInfo`, `ExtensionState`, `ExtensionStats`,
//!   `ExtensionType`.
//! - `Methods`: `Accessors`, `Construction`, `Discovery`, `Lifecycle`,
//!   `Parsing`.
//! - `Test`: the manager tests.

pub mod Contract;

pub mod Methods;

#[cfg(test)]
mod Test;

/// Extension manager for handling extension lifecycle
pub struct ExtensionExtensionManager {
	/// WASM runtime for executing extensions
	pub(in crate::Host::Extension::ExtensionManager) wasm_runtime:
		Arc<WASMRuntime>,

	/// Host configuration
	pub(in crate::Host::Extension::ExtensionManager) config: HostConfig,

	/// Loaded extensions
	pub(in crate::Host::Extension::ExtensionManager) extensions:
		Arc<BBTreeMap<String, ExtensionInfoRow>>,

	/// Extension statistics
	pub(in crate::Host::Extension::ExtensionManager) stats:
		Arc<RwLock<ExtensionStatsRow>>,
}

use std::{
	path::{Path, PathBuf},
	sync::Arc,
};

use bbtree::BBTreeMap;
use anyhow::{Context, Result};
use serde::{Deserialize, Serialize};
use tokio::sync::RwLock;

use crate::{
	Host::{
		Configuration::Config::ConfigurationConfiguration as HostConfig,
		Extension::ExtensionManager::Contract::{
			ExtensionInfo::{
				ContractExtensionInfoRowType as ExtensionInfo,
				ExtensionInfoRow,
			},
			ExtensionState::ContractExtensionState as ExtensionState,
			ExtensionStats::{
				ContractExtensionStats as ExtensionStats,
				ExtensionStatsRow,
			},
		},
	},
	WASM::Engine::Runtime::EngineRuntime as WASMRuntime,
	dev_log,
};
