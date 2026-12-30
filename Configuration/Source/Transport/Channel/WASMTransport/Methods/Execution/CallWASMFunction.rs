//! # Transport::Channel::WASMTransport::Methods::Execution::CallWASMFunction: Call a function in a WASM module
//!
//! ## Contract
//!
//! - Call a function in a WASM module and record both successful calls and
//!   failures in the per-function and transport statistics.
//!
//! ## Limits
//!
//! - A failed call increments the error counters only; it never increments the
//!   call count or the recorded execution time.

impl Struct {

	/// Call a function in a WASM module
	pub async fn CallWASMFunction(
		&self,

		module_id:&str,

		function_name:&str,

		args:Vec<Bytes>,
	) -> anyhow::Result<Bytes> {
		let Clock = Hosted::Time::System_Clock::New();

		dev_log!(
			"wasm",

			"Calling WASM function: {}::{} with {} arguments",

			module_id,

			function_name,

			args.len()
		);

		let Known = self
			.modules
			.lock()
			.map(|Modules| Modules.contains_key(module_id))
			.unwrap_or(false);

		if !Known {
			self.stats.write().await.RecordError();

			return Err(anyhow::anyhow!("Module not found: {}", module_id));
		}

		let outcome:anyhow::Result<Bytes> = (|| {
			let mut Instances = self.instances.lock().map_err(|_| {
				anyhow::anyhow!("Module instances lock poisoned")
			})?;

			let ModuleInstance { store, instance } =
				Instances.get_mut(module_id).ok_or_else(|| {
					anyhow::anyhow!("Module not instantiated: {}", module_id)
				})?;

			let Function = instance
				.get_func(&mut *store, function_name)
				.ok_or_else(|| {
					anyhow::anyhow!(
						"Function not found: {}::{}",

						module_id,

						function_name
					)
				})?;

			let WASMArgs = {
				let mut Context = StoreInstance::new(&mut *store, &*instance);

				MarshalArgsWithGuest(args.clone(), &mut Context)?
			};

			let mut Results = vec![
				wasmtime::Val::I32(0);

				Function.ty(&*store).results().len()
			];

			Function.call(&mut *store, &WASMArgs, &mut Results).map_err(
				|e| {
					anyhow::anyhow!(
						"WASM call failed: {}::{}: {}",

						module_id,

						function_name,

						e
					)
				},
			)?;

			match Results.into_iter().next() {
				Some(Value) => UnmarshalReturn(Value),

				None => Ok(Bytes::new()),
			}
		})();

		let ElapsedMicros =
			Clock.Uptime().as_micros().min(u128::from(u64::MAX)) as u64;

		match outcome {
			Ok(response) => {
				// Update per-function statistics.
				if let Ok(mut Modules) = self.modules.lock() {
					if let Some(module) = Modules.get_mut(module_id) {
						module
							.function_stats
							.entry(function_name.to_string())
							.or_default()
							.RecordCall(ElapsedMicros);
					}
				}

				// Update transport statistics.
				let mut stats = self.stats.write().await;

				stats.RecordSent(
					args.iter().map(|b| b.len() as u64).sum(),

					ElapsedMicros,
				);

				stats.RecordReceived(response.len() as u64);

				Ok(response)
			},

			Err(error) => {
				// Record the failed call on both the per-function counter and
				// the transport error counter.
				if let Ok(mut Modules) = self.modules.lock() {
					if let Some(module) = Modules.get_mut(module_id) {
						module
							.function_stats
							.entry(function_name.to_string())
							.or_default()
							.RecordError();
					}
				}

				self.stats.write().await.RecordError();

				Err(error)
			},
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
		Channel::WASMTransport::{
			Contract::ModuleInstance::Struct as ModuleInstance,
			Struct,
		},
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
