//! # Transport::Channel::WASMTransport::Methods::Metadata::GetModules: Get all loaded modules
//!
//! ## Contract
//!
//! - Get all loaded modules.
//!
//! ## Limits
//!
//! - See the item contract below for details.

impl ChannelWASMTransport {

	/// Get all loaded modules
	pub async fn GetModules(&self) -> BBTreeMap<String, WASMModuleInfo> {
		self.modules
			.lock()
			.map(|Modules| {
				Modules.iter().map(|(k, v)| (k.clone(), v.clone())).collect()
			})
			.unwrap_or_default()
	}
}

use std::{path::PathBuf, sync::{
		Arc,
		atomic::{AtomicBool, Ordering},
	}};

use async_trait::async_trait;

use base64::Engine;

use bbtree::unsync::BBTreeMap;

use bytes::Bytes;

use serde::{Deserialize, Serialize};

use tokio::sync::RwLock;

use crate::{
	Transport::{
		Channel::WASMTransport::{
			Contract::WASMModuleInfo::ContractWASMModuleInfo as WASMModuleInfo,
			ChannelWASMTransport,
		},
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
				Codec::{
					MarshalArgsWithGuest::Fn as MarshalArgsWithGuest,
					UnmarshalReturn::Fn as UnmarshalReturn,
				},
				BridgeHostBridge as HostBridgeImpl,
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
