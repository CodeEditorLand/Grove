//! # Transport::Channel::WASMTransport::Methods::Construction::New: Creates a WASM transport with the given WASI flag, memory limit and
//!
//! ## Contract
//!
//! - Creates a WASM transport with the given WASI flag, memory limit and.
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
	/// Creates a WASM transport with the given WASI flag, memory limit and
	/// execution-time budget, using the default transport configuration.
	///
	/// # Errors
	///
	/// Returns an error when the WASM runtime cannot be created.
	pub async fn new(
		enable_wasi:bool,

		memory_limit_mb:u64,

		max_execution_time_ms:u64,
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
