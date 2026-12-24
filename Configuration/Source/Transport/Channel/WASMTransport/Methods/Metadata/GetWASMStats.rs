//! # Transport::Channel::WASMTransport::Methods::Metadata::GetWASMStats: Get WASM runtime statistics
//!
//! ## Contract
//!
//! - Get WASM runtime statistics.
//!
//! ## Limits
//!
//! - See the item contract below for details.

use crate::Transport::Channel::WASMTransport::Struct;

use std::{
	collections::HashMap,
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
		Strategy::{
			TransportStats::Struct as TransportStats,
			TransportStrategy::Trait as TransportStrategy,
			TransportType::Enum as TransportType,
		},
		TransportConfig::Struct as TransportConfig,
	},
	WASM::{
		Bridge::{
			GuestMemory::Store::StoreInstance::Struct as StoreInstance,
			HostBridge::{
				Codec::{
					MarshalArgsWithGuest::Fn as MarshalArgsWithGuest,
					UnmarshalReturn::Fn as UnmarshalReturn,
				},
				Struct as HostBridgeImpl,
			},
		},
		Engine::{
			MemoryManager::{
				Contract::MemoryLimits::Struct as MemoryLimits,
				Struct as MemoryManagerImpl,
			},
			Runtime::{
				Contract::{
					StoreData::Struct as StoreData,
					WASMConfig::Struct as WASMConfig,
				},
				Struct as WASMRuntime,
			},
		},
		WASMStats::Struct as WASMStats,
	},
	dev_log,
};

impl Struct {
	/// Get WASM runtime statistics
	pub async fn GetWASMStats(&self) -> WASMStats {
		let memory_manager = self.memory_manager.read().await;

		let ModuleCount =
			self.modules.lock().map(|Modules| Modules.len()).unwrap_or(0);

		WASMStats {
			active_instances:ModuleCount,

			function_calls:self.stats.read().await.messages_sent, /* approximation:
			                                                       * sent messages stand in
			                                                       * for calls */

			modules_loaded:ModuleCount,

			total_execution_time_ms:0, // not tracked; always 0

			total_memory_mb:memory_manager.CurrentUsageMB() as u64,
		}
	}
}
