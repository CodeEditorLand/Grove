//! # Transport::Channel::WASMTransport::Methods::Construction::New: creates a WASM transport with the given WASI flag, memory limit and execution-time budget, using the default transport configuration
//!
//! ## Contract
//!
//! - creates a WASM transport with the given WASI flag, memory limit and
//!   execution-time budget, using the default transport configuration.
//!
//! ## Limits
//!
//! - See the item contract below for details.

impl ChannelWASMTransport {
	/// Creates a WASM transport with the given WASI flag, memory limit and
	/// execution-time budget, using the default transport configuration.
	///
	/// # Errors
	///
	/// Returns an error when the WASM runtime cannot be created.
	pub async fn new(
		enable_wasi: bool,

		memory_limit_mb: u64,

		max_execution_time_ms: u64,
	) -> anyhow::Result<Self> {
		Self::WithConfig(
			WASMConfig::new(
				memory_limit_mb,
				max_execution_time_ms,
				enable_wasi,
			),
			TransportConfig::default(),
		)
		.await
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
