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

impl ChannelWASMTransport {
	/// Get WASM runtime statistics from the live registries.
	pub async fn GetWASMStats(&self) -> WASMStatsRow {
		let memory_manager = self.memory_manager.read().await;

		let (modules_loaded, function_calls, total_time_us) =
			match self.modules.lock() {
				Ok(Modules) => {
					let mut Calls: u64 = 0;

					let mut TotalMicros: u128 = 0;

					for (_ID, Module) in Modules.iter() {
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

		WASMStatsRow::From_Body(
			String::from("Grove.WASMStats"),
			WASMStats {
				active_instances: self
					.instances
					.lock()
					.map(|Instances| Instances.len())
					.unwrap_or(0),

				function_calls,

				modules_loaded,

				total_execution_time_ms: u64::try_from(total_time_us / 1_000)
					.unwrap_or(u64::MAX),

				total_memory_mb: memory_manager.CurrentUsageMB() as u64,
			},
		)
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
		WASMStats::{WASMStatsRow, WASMWASMStats as WASMStats},
	},
	dev_log,
};
