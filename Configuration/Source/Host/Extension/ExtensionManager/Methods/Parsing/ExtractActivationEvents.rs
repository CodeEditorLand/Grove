//! # Host::Extension::ExtensionManager::Methods::Parsing::ExtractActivationEvents: Extract activation events from manifest
//!
//! ## Contract
//!
//! - Extract activation events from manifest.
//!
//! ## Limits
//!
//! - See the item contract below for details.

impl Struct {
	/// Extract activation events from manifest
	pub(in crate::Host::Extension::ExtensionManager) fn ExtractActivationEvents(
		&self,

		manifest:&serde_json::Value,
	) -> Vec<String> {
		G!(manifest
			|> Key("activationEvents")
			|> Listed
			|> Map(|arr| {
				arr.iter()
					.filter_map(|v| v.as_str().map(|s| s.to_string()))
					.collect()
			})
			|> Default)
	}
}

use crate::Host::Extension::ExtensionManager::Struct;

use std::{
	path::{Path, PathBuf},
	sync::Arc,
};

use bbtree::BBTreeMap;
use anyhow::{Context, Result};
use serde::{Deserialize, Serialize};
use tokio::sync::RwLock;

use crate::{
	Host::Configuration::Config::Struct as HostConfig,
	WASM::Engine::Runtime::Struct as WASMRuntime,
	dev_log,
};
