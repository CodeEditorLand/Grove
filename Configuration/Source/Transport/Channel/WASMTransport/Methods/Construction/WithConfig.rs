//! # Transport::Channel::WASMTransport::Methods::Construction::WithConfig: Create a new WASM transport with custom configuration
//!
//! ## Contract
//!
//! - Create a new WASM transport with custom configuration.
//!
//! ## Limits
//!
//! - See the item contract below for details.

impl ChannelWASMTransport {
	/// Create a new WASM transport with custom configuration
	///
	/// Async because the runtime must be built on the *ambient* reactor. The
	/// previous version created a private tokio runtime and blocked on
	/// `WASMRuntime::new` inside it, which (a) panicked when called from a
	/// runtime context ("Cannot block the current thread from within a
	/// runtime") and (b) spawned the epoch ticker on that temporary runtime,
	/// which was dropped at the end of the statement - killing the ticker, so
	/// the per-store epoch deadline never advanced and the wall-clock bound
	/// silently degraded to fuel-only.
	///
	/// # Errors
	///
	/// Returns an error when the WASM runtime cannot be created.
	pub async fn WithConfig(
		wasm_config: WASMConfig,

		transport_config: TransportConfig,
	) -> anyhow::Result<Self> {
		// `WASMRuntime::new` spawns its epoch ticker via
		// `Handle::try_current()`, so awaiting it here puts the ticker on the
		// caller's reactor, whose lifetime outlives this constructor.
		// Read the memory ceiling before the config moves into the runtime;
		// cloning the whole config (including WASI grant vectors) just to
		// read one integer back is wasted startup work.
		let memory_limit_mb = wasm_config.memory_limit_mb;

		let runtime =
			Arc::new(WASMRuntime::new(wasm_config).await.map_err(|e| {
				anyhow::anyhow!("Failed to create WASM runtime: {}", e)
			})?);

		let memory_manager =
			Arc::new(RwLock::new(MemoryManagerImpl::new(MemoryLimits::new(
				memory_limit_mb,
				(memory_limit_mb as f64 * 0.75) as u64,
				100,
			))));

		Ok(Self {
			bridge: Arc::new(HostBridgeImpl::new()),
			config: transport_config,
			connected: Arc::new(AtomicBool::new(true)),
			instances: Arc::new(std::sync::Mutex::new(BBTreeMap::new())),
			memory_manager,
			modules: Arc::new(std::sync::Mutex::new(BBTreeMap::new())),
			runtime, /* WASM transport is
			          * always "connected"
			          * locally */
			stats: Arc::new(RwLock::new(TransportStats::default())),
		})
	}
}

use std::{
	path::PathBuf,
	sync::{
		Arc,
		atomic::{AtomicBool, Ordering},
	},
};

use async_trait::async_trait;
use base64::Engine;
use bbtree::unsync::BBTreeMap;
use bytes::Bytes;
use serde::{Deserialize, Serialize};
use tokio::sync::RwLock;

use crate::{
	Transport::{
		Channel::WASMTransport::ChannelWASMTransport,
		Strategy::{
			TransportStats::StrategyTransportStats as TransportStats,
			TransportStrategy::StrategyTransportStrategy as TransportStrategy,
			TransportType::StrategyTransportType as TransportType,
		},
		TransportConfig::TransportConfiguration as TransportConfig,
	},
	WASM::{
		Bridge::{
			GuestMemory::Store::StoreInstance::StoreStoreInstance as StoreInstance,
			HostBridge::{
				BridgeHostBridge as HostBridgeImpl,
				Codec::{
					MarshalArgsWithGuest::Fn as MarshalArgsWithGuest,
					UnmarshalReturn::Fn as UnmarshalReturn,
				},
			},
		},
		Engine::{
			MemoryManager::{
				Contract::MemoryLimits::ContractMemoryLimits as MemoryLimits,
				EngineMemoryManager as MemoryManagerImpl,
			},
			Runtime::{
				Contract::{
					StoreData::ContractStoreData as StoreData,
					WASMConfig::WASMConfiguration as WASMConfig,
				},
				EngineRuntime as WASMRuntime,
			},
		},
		WASMStats::WASMWASMStats as WASMStats,
	},
	dev_log,
};
