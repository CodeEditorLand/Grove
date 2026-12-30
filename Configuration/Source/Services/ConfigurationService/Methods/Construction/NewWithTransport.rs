//! # Services::ConfigurationService::Methods::Construction::NewWithTransport: Create a configuration service wired to a Mountain transport;
//!
//! ## Contract
//!
//! - Create a configuration service wired to a Mountain transport;.
//!
//! ## Limits
//!
//! - See the item contract below for details.

impl Struct {

	/// Create a configuration service wired to a Mountain transport;
	/// `GetAsync` and `SetAsync` then forward to Mountain.
	pub fn NewWithTransport(
		config_path:Option<PathBuf>,

		transport:Arc<Transport>,
	) -> Self {
		let mut Service = Self::new(config_path);

		Service.transport = Some(transport);

		Service
	}
}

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
	Services::{ConfigurationService::Struct, Service::Trait as Service},
	Transport::Strategy::Transport::Enum as Transport,
	dev_log,
};
