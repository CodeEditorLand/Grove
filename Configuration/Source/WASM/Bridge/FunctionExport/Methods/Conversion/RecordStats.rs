//! # WASM::Bridge::FunctionExport::Methods::Conversion::RecordStats: Record one call in a function's `FunctionStats` when stats are on
//!
//! ## Contract
//!
//! - Record one call in a function's `FunctionStats` when stats are on.
//!
//! ## Limits
//!
//! - See the item contract below for details.

use crate::WASM::Bridge::FunctionExport::Struct;

use crate::WASM::Bridge::FunctionExport::Contract::RegisteredHostFunction::Struct as RegisteredHostFunction;
use crate::WASM::Bridge::FunctionExport::Contract::FunctionStats::Struct as FunctionStats;

use std::sync::Arc;

use bbtree::BBTreeMap;
use anyhow::Result;
use serde::{Deserialize, Serialize};
use wasmtime::{Caller, Linker, Val};

use crate::{
	WASM::Bridge::{
		GuestMemory::{
			Constants::DefaultMemoryExport::Const as DefaultMemoryExport,
			Contract::GuestMemoryContext::Trait as GuestMemoryContext,
		},
		HostBridge::{
			Contract::{
				Callback::HostFunctionCallback::Type as HostFunctionCallback,
				Signature::{
					FunctionSignature::Struct as FunctionSignature,
					ParamType::Enum as ParamType,
					ReturnType::Enum as ReturnType,
				},
			},
			Struct as HostBridgeImpl,
			Struct as HostBridge,
		},
	},
	dev_log,
};

impl Struct {
	/// Record one call in a function's `FunctionStats` when stats are on.
	pub(in crate::WASM::Bridge::FunctionExport) fn RecordStats(
		Stats:&Arc<BBTreeMap<String, RegisteredHostFunction>>,

		Key:&str,

		Enabled:bool,

		Micros:u64,

		Failed:bool,
	) {
		if !Enabled {
			return;
		}

		let Now = std::time::SystemTime::now()
			.duration_since(std::time::UNIX_EPOCH)
			.map(|d| d.as_secs())
			.unwrap_or(0);

		let _ = Stats.update(Key, |_, Entry| {
			Entry.stats.call_count += 1;

			Entry.stats.total_execution_ns = Entry
				.stats
				.total_execution_ns
				.saturating_add(Micros.saturating_mul(1_000));

			Entry.stats.last_call_at = Some(Now);

			if Failed {
				Entry.stats.error_count += 1;
			}
		});
	}
}
