//! # Services::ConfigurationService::Methods::Files::LoadFromFile: Load configuration from a file
//!
//! ## Contract
//!
//! - Load configuration from a file.
//!
//! ## Limits
//!
//! - See the item contract below for details.

impl Struct {
	/// Load configuration from a file
	pub async fn LoadFromFile(
		&self,

		path:&Path,

		scope:ConfigurationScope,
	) -> Result<()> {
		dev_log!("config", "Loading configuration from: {:?}", path);

		self.LoadFromValue(
			{
				let Eliminated:Value = serde_json::from_str(
					&tokio::fs::read_to_string(path)
						.await
						.context("Failed to read configuration file")?,
				)
				.context("Failed to parse configuration file")?;

				Eliminated
			},
			scope,
		)
		.await?;

		// Store path for future reference
		if let Ok(mut Paths) = self.config_paths.write() {
			let _ = Paths.insert(scope, path.to_path_buf());
		}

		dev_log!("config", "Configuration loaded successfully");

		Ok(())
	}
}

use crate::Services::ConfigurationService::Struct;

use crate::Services::ConfigurationService::Contract::ConfigurationScope::Enum as ConfigurationScope;

use std::{
	collections::HashMap,
	path::{Path, PathBuf},
	sync::{
		Arc,
		atomic::{AtomicBool, Ordering},
	},
};

use bbtree::unsync::BBTreeMap;
use anyhow::{Context, Result};
use serde_json::Value;
use tokio::sync::RwLock;

use crate::{
	Services::Service::Trait as Service,
	Transport::Strategy::Transport::Enum as Transport,
	dev_log,
};
