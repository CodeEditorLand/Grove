//! # Host::ExtensionHost: the extension host controller
//!
//! ## What this is
//!
//! The main Grove extension host controller: owns host config, transport,
//! extension manager, WASM runtime and activation orchestration, and
//! coordinates the host lifecycle and extension execution.
//!
//! ## What it refuses
//!
//! - Nothing at this level: lifecycle failures return `anyhow::Result` errors
//!   with context; the activation engine owns per-extension failures.

use std::{path::PathBuf, sync::Arc};

use anyhow::{Context, Result};
use serde::{Deserialize, Serialize};
use tokio::sync::RwLock;

use crate::{
	Host::{
		Activation,
		Activation::{
			ActivationReport::{self, Failure},
			Result::ActivationResult,
		},
		Config::HostConfig,
		ExtensionManager::ExtensionManagerImpl,
	},
	Transport::Strategy::Transport,
	WASM::Runtime::{WASMConfig, WASMRuntime},
	dev_log,
};

/// Main extension host controller
pub struct ExtensionHostImpl {
	/// Host configuration
	config:HostConfig,

	/// Transport for communication
	transport:Transport,

	/// Extension manager
	extension_manager:Arc<ExtensionManagerImpl>,

	/// Activation engine
	activation_engine:Arc<Activation::ActivationEngine::ActivationEngine>,

	/// WASM runtime
	wasm_runtime:Arc<WASMRuntime>,

	/// Active extensions
	active_extensions:Arc<RwLock<Vec<String>>>,

	/// Host state
	state:Arc<RwLock<HostState>>,
}

/// Host state
#[derive(Debug, Clone, PartialEq)]
pub enum HostState {
	/// Host has been created but not initialized
	Created,

	/// Host is ready to accept extensions
	Ready,

	/// Host is running with active extensions
	Running,

	/// Host is shutting down
	ShuttingDown,

	/// Host has been terminated
	Terminated,
}

/// Host statistics
#[derive(Debug, Clone, Default, Serialize, Deserialize)]
pub struct HostStats {
	/// Number of loaded extensions
	pub loaded_extensions:usize,

	/// Number of active extensions
	pub active_extensions:usize,

	/// Total number of activations
	pub total_activations:u64,

	/// Total activation time in milliseconds
	pub total_activation_time_ms:u64,

	/// Number of API calls made
	pub api_calls:u64,

	/// Number of errors encountered
	pub errors:u64,

	/// Host uptime in seconds
	pub uptime_seconds:u64,
}

impl ExtensionHostImpl {
	/// Create a new extension host
	///
	/// # Arguments
	///
	/// * `transport` - The communication transport to use
	///
	/// # Example
	///
	/// ```rust,no_run
	/// use Grove::{
	/// 	Host::ExtensionHost::ExtensionHostImpl,
	/// 	Transport::Strategy::Transport,
	/// };
	///
	/// # async fn example() -> anyhow::Result<()> {
	/// let transport = Transport::default();
	/// let host = ExtensionHostImpl::new(transport).await?;
	/// # Ok(())
	/// # }
	/// ```
	pub async fn new(transport:Transport) -> Result<Self> {
		Self::with_config(transport, HostConfig::default()).await
	}

	/// Create a new extension host with custom configuration
	///
	/// Convenience constructor: the WASM runtime is built from
	/// [`WASMConfig::default()`]. Callers carrying limits from the command line
	/// (memory limit, execution time, WASI) must use [`Self::with_runtime`] or
	/// go through `RuntimeBuild`, which builds the runtime from those values.
	pub async fn with_config(
		transport:Transport,

		config:HostConfig,
	) -> Result<Self> {
		let wasm_runtime =
			Arc::new(WASMRuntime::new(WASMConfig::default()).await?);

		Self::with_runtime(transport, wasm_runtime, config).await
	}

	/// Create a new extension host around an already-built WASM runtime
	///
	/// The supplied runtime is the one the host uses, so its
	/// `memory_limit_mb`, `max_execution_time_ms` and `enable_wasi` are the
	/// live limits. This module never overrides them.
	pub async fn with_runtime(
		transport:Transport,

		wasm_runtime:Arc<WASMRuntime>,

		config:HostConfig,
	) -> Result<Self> {
		dev_log!("grove", "Creating extension host with config: {:?}", config);

		dev_log!(
			"grove",
			"Using WASM runtime config: {:?}",
			wasm_runtime.config()
		);

		// Connect transport
		transport.connect().await.context("Failed to connect transport")?;

		// Create extension manager
		let extension_manager = Arc::new(ExtensionManagerImpl::new(
			Arc::clone(&wasm_runtime),
			config.clone(),
		));

		// Create activation engine
		let activation_engine =
			Arc::new(Activation::ActivationEngine::ActivationEngine::new(
				Arc::clone(&extension_manager),
				config.clone(),
			));

		dev_log!("grove", "Extension host created successfully");

		Ok(Self {
			config,
			transport,
			extension_manager,
			activation_engine,
			wasm_runtime,
			active_extensions:Arc::new(RwLock::new(Vec::new())),
			state:Arc::new(RwLock::new(HostState::Created)),
		})
	}

	/// Load an extension from a path
	pub async fn load_extension(&self, path:&PathBuf) -> Result<String> {
		dev_log!("extensions", "Loading extension from: {:?}", path);

		let extension_id = self
			.extension_manager
			.load_extension(path)
			.await
			.context("Failed to load extension")?;

		dev_log!("extensions", "Extension loaded: {}", extension_id);

		*self.state.write().await = HostState::Ready;

		Ok(extension_id)
	}

	/// Unload an extension
	pub async fn unload_extension(&self, extension_id:&str) -> Result<()> {
		dev_log!("extensions", "Unloading extension: {}", extension_id);

		self.extension_manager
			.unload_extension(extension_id)
			.await
			.context("Failed to unload extension")?;

		dev_log!("extensions", "Extension unloaded: {}", extension_id);

		Ok(())
	}

	/// Activate an extension
	///
	/// Returns the result the activation engine produced. A guest that traps
	/// while `activate` runs is an `Err` whose chain still carries the typed
	/// `ActivationError`, so the trap code is not lost on the way out.
	pub async fn activate(
		&self,

		extension_id:&str,
	) -> Result<ActivationResult> {
		dev_log!("extensions", "Activating extension: {}", extension_id);

		let start = std::time::Instant::now();

		let result = self
			.activation_engine
			.activate(extension_id)
			.await
			.context("Failed to activate extension")?;

		let elapsed = start.elapsed().as_millis() as u64;

		if result.success {
			dev_log!(
				"extensions",
				"Extension activated in {}ms: {}",
				elapsed,
				extension_id
			);

			// Track active extension
			let mut active = self.active_extensions.write().await;

			if !active.contains(&extension_id.to_string()) {
				active.push(extension_id.to_string());
			}

			*self.state.write().await = HostState::Running;
		} else {
			dev_log!(
				"extensions",
				"error: extension activation failed: {}",
				extension_id
			);
		}

		Ok(result)
	}

	/// Deactivate an extension
	pub async fn deactivate(&self, extension_id:&str) -> Result<()> {
		dev_log!("extensions", "Deactivating extension: {}", extension_id);

		self.activation_engine
			.deactivate(extension_id)
			.await
			.context("Failed to deactivate extension")?;

		// Remove from active extensions
		let mut active = self.active_extensions.write().await;

		active.retain(|id| id != extension_id);

		dev_log!("extensions", "Extension deactivated: {}", extension_id);

		Ok(())
	}

	/// Activate all loaded extensions
	///
	/// Every extension is attempted and every outcome is reported: the
	/// returned report carries the ones that activated and the ones that did
	/// not, each failure with its typed reason. A caller that needs a non-zero
	/// exit on failure inspects `is_complete` instead of counting log lines.
	pub async fn activate_all(
		&self,
	) -> Result<ActivationReport::ActivationReport> {
		dev_log!("extensions", "Activating all extensions");

		let extensions = self.extension_manager.list_extensions().await;

		let mut report = ActivationReport::ActivationReport::New();

		for extension_id in extensions {
			match self.activate(&extension_id).await {
				Ok(result) if result.success => report.activated.push(result),

				Ok(result) => {
					let reason = result.error.unwrap_or_else(|| {
						"activation reported failure".to_string()
					});

					dev_log!(
						"extensions",
						"error: failed to activate {}: {}",
						extension_id,
						reason
					);

					report.failed.push(ActivationReport::Failure::Struct {
						extension_id,
						error:anyhow::anyhow!(reason),
					});
				},

				Err(error) => {
					dev_log!(
						"extensions",
						"error: failed to activate {}: {:#}",
						extension_id,
						error
					);

					report.failed.push(ActivationReport::Failure::Struct {
						extension_id,
						error,
					});
				},
			}
		}

		dev_log!(
			"extensions",
			"warn: activated {} extensions, {} failed",
			report.activated.len(),
			report.failed.len()
		);

		Ok(report)
	}

	/// Deactivate all active extensions
	pub async fn deactivate_all(&self) -> Result<()> {
		dev_log!("extensions", "Deactivating all extensions");

		let active = self.active_extensions.read().await.clone();

		for extension_id in active {
			match self.deactivate(&extension_id).await {
				Err(e) => {
					dev_log!(
						"extensions",
						"error: failed to deactivate {}: {}",
						extension_id,
						e
					);
				},

				Ok(_) => {},
			}
		}

		*self.state.write().await = HostState::Ready;

		Ok(())
	}

	/// Get host statistics
	pub async fn stats(&self) -> HostStats {
		let active_extensions = self.active_extensions.read().await.len();

		let loaded_extensions =
			self.extension_manager.list_extensions().await.len();

		let extension_stats = self.extension_manager.stats().await;

		HostStats {
			loaded_extensions,

			active_extensions,

			total_activations:extension_stats.total_activated as u64,

			total_activation_time_ms:extension_stats.total_activation_time_ms,

			api_calls:0, // Track through API bridge

			errors:extension_stats.errors,

			uptime_seconds:0, // Track from host start time
		}
	}

	/// Get host state
	pub async fn state(&self) -> HostState { self.state.read().await.clone() }

	/// Get the transport
	pub fn transport(&self) -> &Transport { &self.transport }

	/// Get the extension manager
	pub fn extension_manager(&self) -> &Arc<ExtensionManagerImpl> {
		&self.extension_manager
	}

	/// Get the activation engine
	pub fn activation_engine(
		&self,
	) -> &Arc<Activation::ActivationEngine::ActivationEngine> {
		&self.activation_engine
	}

	/// Get the WASM runtime
	pub fn wasm_runtime(&self) -> &Arc<WASMRuntime> { &self.wasm_runtime }

	/// Shutdown the host and clean up resources
	pub async fn shutdown(&self) -> Result<()> {
		dev_log!("lifecycle", "Shutting down extension host");

		*self.state.write().await = HostState::ShuttingDown;

		// Deactivate all extensions
		match self.deactivate_all().await {
			Err(e) => {
				dev_log!(
					"lifecycle",
					"error: error deactivating extensions during shutdown: {}",
					e
				);
			},

			Ok(_) => {},
		}

		// Close transport
		match self.transport.close().await {
			Err(e) => {
				dev_log!(
					"lifecycle",
					"error: error closing transport during shutdown: {}",
					e
				);
			},

			Ok(_) => {},
		}

		// Shutdown WASM runtime
		match self.wasm_runtime.shutdown().await {
			Err(e) => {
				dev_log!(
					"wasm",
					"error: error shutting down WASM runtime: {}",
					e
				);
			},

			Ok(_) => {},
		}

		*self.state.write().await = HostState::Terminated;

		dev_log!("lifecycle", "Extension host shutdown complete");

		Ok(())
	}
}

impl Drop for ExtensionHostImpl {
	fn drop(&mut self) {
		dev_log!("lifecycle", "ExtensionHost dropped");
	}
}

#[cfg(test)]
mod Test {

	use super::*;

	#[tokio::test]
	async fn test_host_state() {
		assert_eq!(HostState::Created, HostState::Created);

		assert_eq!(HostState::Ready, HostState::Ready);

		assert_eq!(HostState::Running, HostState::Running);
	}

	#[test]
	fn test_host_stats_default() {
		let stats = HostStats::default();

		assert_eq!(stats.loaded_extensions, 0);

		assert_eq!(stats.active_extensions, 0);
	}

	#[test]
	fn test_host_config_default() {
		let config = HostConfig::default();

		assert_eq!(config.max_extensions, 100);

		assert_eq!(config.lazy_activation, true);
	}
}
