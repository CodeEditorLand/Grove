//! # Services::ConfigurationService::Service: Service trait implementation
//!
//! ## Contract
//!
//! - Implements `Services::Service::Trait` for `Struct`: `name` returns the
//!   configured name, `start`/`stop` flip the running flag and `IsRunning`
//!   reads it.
//!
//! ## Limits
//!
//! - Start and stop do no I/O beyond logging and the flag.

impl Service for Struct {

	fn name(&self) -> &str { &self.name }

	async fn start(&self) -> Result<()> {
		dev_log!("config", "Starting configuration service");

		self.running.store(true, Ordering::Release);

		dev_log!("config", "Configuration service started");

		Ok(())
	}

	async fn stop(&self) -> Result<()> {
		dev_log!("config", "Stopping configuration service");

		self.running.store(false, Ordering::Release);

		dev_log!("config", "Configuration service stopped");

		Ok(())
	}

	async fn IsRunning(&self) -> bool { self.running.load(Ordering::Acquire) }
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

use super::Struct;

use crate::{
	Services::Service::Trait as Service,
	Transport::Strategy::Transport::Enum as Transport,
	dev_log,
};
