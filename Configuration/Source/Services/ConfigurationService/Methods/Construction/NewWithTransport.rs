//! # Services::ConfigurationService::Methods::Construction::NewWithTransport: create a configuration service wired to a Mountain transport; `GetAsync` and `SetAsync` then forward to Mountain
//!
//! ## Contract
//!
//! - create a configuration service wired to a Mountain transport; `GetAsync`
//!   and `SetAsync` then forward to Mountain.
//!
//! ## Limits
//!
//! - See the item contract below for details.

impl ServicesConfigurationService {
	/// Create a configuration service wired to a Mountain transport;
	/// `GetAsync` and `SetAsync` then forward to Mountain.
	pub fn NewWithTransport(
		config_path: Option<PathBuf>,

		transport: Arc<Transport>,
	) -> Self {
		let mut Service = Self::new(config_path);

		Service.transport = Some(transport);

		Service
	}
}

use std::{
	path::{Path, PathBuf},
	sync::{
		Arc,
		atomic::{AtomicBool, Ordering},
	},
};

use anyhow::{Context, Result};
use serde_json::Value;
use tokio::sync::RwLock;

use crate::{
	Services::{
		ConfigurationService::ServicesConfigurationService,
		Service::ServicesService as Service,
	},
	Transport::Strategy::Transport::StrategyTransport as Transport,
	dev_log,
};
