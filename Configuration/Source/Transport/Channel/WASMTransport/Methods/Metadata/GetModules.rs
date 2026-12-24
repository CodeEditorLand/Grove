//! # Transport::Channel::WASMTransport::Methods::Metadata::GetModules: Get all loaded modules
//!
//! ## Contract
//!
//! - Get all loaded modules.
//!
//! ## Limits
//!
//! - See the item contract below for details.

impl Struct {
	/// Get all loaded modules
	pub async fn GetModules(&self) -> HashMap<String, WASMModuleInfo> {
		self.modules
			.lock()
			.map(|Modules| {
				Modules.iter().map(|(k, v)| (k.clone(), v.clone())).collect()
			})
			.unwrap_or_default()
	}
}

use crate::Transport::Channel::WASMTransport::Struct;

use crate::Transport::Channel::WASMTransport::Contract::WASMModuleInfo::Struct as WASMModuleInfo;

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
