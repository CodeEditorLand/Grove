//! # Transport::Channel::WASMTransport::Methods::Metadata::MemoryManager: Get a reference to the memory manager
//!
//! ## Contract
//!
//! - Get a reference to the memory manager.
//!
//! ## Limits
//!
//! - See the item contract below for details.

impl ChannelWASMTransport {
	/// Get a reference to the memory manager
	pub fn MemoryManager(&self) -> &Arc<RwLock<MemoryManagerImpl>> {
		&self.memory_manager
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
