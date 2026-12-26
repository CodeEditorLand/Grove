//! # Transport::Channel::WASMTransport::Methods::Metadata::GetWASMStats: Get WASM runtime statistics
//!
//! ## Contract
//!
//! - Get WASM runtime statistics: loaded modules, active instances, total
//!   function calls and total guest execution time are read from the live
//!   module and instance registries.
//!
//! ## Limits
//!
//! - Execution time is the sum of the recorded per-function call durations,
//!   truncated to whole milliseconds.

impl Struct {
	/// Get WASM runtime statistics from the live registries.
	pub async fn GetWASMStats(&self) -> WASMStats {
		let memory_manager = self.memory_manager.read().await;

		let (modules_loaded, function_calls, total_time_us) =
			match self.modules.lock() {
				Ok(Modules) => {
					let mut Calls:u64 = 0;

					let mut TotalMicros:u128 = 0;

					for (_Id, Module) in Modules.iter() {
						for Stats in Module.function_stats.values() {
							Calls = Calls.saturating_add(Stats.call_count);

							TotalMicros = TotalMicros.saturating_add(
								u128::from(Stats.total_time_us),
							);
						}
					}

					(Modules.len(), Calls, TotalMicros)
				},

				Err(_) => (0usize, 0u64, 0u128),
			};

		let active_instances =
			self.instances.lock().map(|Instances| Instances.len()).unwrap_or(0);

		WASMStats {
			active_instances,

			function_calls,

			modules_loaded,

			total_execution_time_ms:u64::try_from(total_time_us / 1_000)
				.unwrap_or(u64::MAX),

			total_memory_mb:memory_manager.CurrentUsageMB() as u64,
		}
	}
}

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
		Channel::WASMTransport::Struct,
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
