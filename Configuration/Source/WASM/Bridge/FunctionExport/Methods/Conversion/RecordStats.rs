//! # WASM::Bridge::FunctionExport::Methods::Conversion::RecordStats: Record one call in a function's `FunctionStats` when stats are on
//!
//! ## Contract
//!
//! - Record one call in a function's `FunctionStats` when stats are on.
//!
//! ## Limits
//!
//! - See the item contract below for details.

impl BridgeFunctionExport {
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

		let Now = Hosted::Time::Now_Seconds::Fn();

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

use std::sync::Arc;

use bbtree::BBTreeMap;
use anyhow::Result;
use serde::{Deserialize, Serialize};
use wasmtime::{Caller, Linker, Val};

use crate::{
	WASM::Bridge::{
		FunctionExport::{
			Contract::{
				FunctionStats::ContractFunctionStats as FunctionStats,
				RegisteredHostFunction::ContractRegisteredHostFunction as RegisteredHostFunction,
			},
			BridgeFunctionExport,
		},
		GuestMemory::{
			Constants::DefaultMemoryExport::Const as DefaultMemoryExport,
			Contract::GuestMemoryContext::ContractGuestMemoryContext as GuestMemoryContext,
		},
		HostBridge::{
			Contract::{
				Callback::HostFunctionCallback::CallbackHostFunctionCallback as HostFunctionCallback,
				Signature::{
					FunctionSignature::SignatureFunctionSignature as FunctionSignature,
					ParamType::SignatureParamType as ParamType,
					ReturnType::SignatureReturnType as ReturnType,
				},
			},
			BridgeHostBridge as HostBridgeImpl,
			BridgeHostBridge as HostBridge,
		},
	},
	dev_log,
};
