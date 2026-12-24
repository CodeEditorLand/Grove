//! # Services::ConfigurationService::Methods::Files::SaveToFile: Save configuration to a file
//!
//! ## Contract
//!
//! - Save configuration to a file.
//!
//! ## Limits
//!
//! - See the item contract below for details.

impl Struct {
	/// Save configuration to a file
	pub async fn SaveToFile(
		&self,

		path:&Path,

		scope:ConfigurationScope,
	) -> Result<()> {
		dev_log!("config", "Saving configuration to: {:?}", path);

		tokio::fs::write(
			path,
			serde_json::to_string_pretty(&Value::Object(
				self.GetAllInScope(scope)
					.await
					.into_iter()
					.map(|(k, v)| (k, v))
					.collect(),
			))
			.context("Failed to serialize configuration")?,
		)
		.await
		.context("Failed to write configuration file")?;

		if let Ok(mut Paths) = self.config_paths.write() {
			let _ = Paths.insert(scope, path.to_path_buf());
		}

		dev_log!("config", "Configuration saved successfully");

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
