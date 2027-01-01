//! # Transport::Channel::WASMTransport::Test: WASM transport tests
//!
//! ## Contract
//!
//! - Covers transport creation, function call stats, close state, stats
//!   snapshot, function-call refusals and the `send` wire format's
//!   comma-separated base64 arguments (with a single blob still one argument).
//! - `MUST NOT` ship: the module compiles only under `#[cfg(test)]`.
//!
//! ## Limits
//!
//! - No test here connects a real external transport.

#[cfg(test)]
mod Test {
	/// Asserts a new transport starts connected.
	#[tokio::test]
	async fn test_wasm_transport_creation() {
		let result = WASMTransportImpl::new(true, 512, 30000).await;

		assert!(result.is_ok());

		// WASM transport should always be connected
		assert!(result.unwrap().IsConnected());
	}

	/// Asserts `RecordCall` increments the count and records the time and
	/// timestamp.
	#[test]
	fn test_function_call_stats() {
		let mut stats = FunctionCallStats::default();

		stats.RecordCall(100);

		assert_eq!(stats.call_count, 1);

		assert_eq!(stats.total_time_us, 100);

		assert!(stats.last_call_at.is_some());
	}

	/// Asserts `close` clears the connected flag.
	#[tokio::test]
	async fn test_wasm_transport_not_connected_after_close() {
		let transport = WASMTransportImpl::new(true, 512, 30000).await.unwrap();

		let _:anyhow::Result<()> =
			transport.close().await.map_err(|e| anyhow::anyhow!(e.to_string()));

		assert!(!transport.IsConnected());
	}

	/// Asserts a fresh transport reports no loaded modules or active
	/// instances.
	#[tokio::test]
	async fn test_get_wasm_stats() {
		let transport = WASMTransportImpl::new(true, 512, 30000).await.unwrap();

		let stats = transport.GetWASMStats().await;

		assert_eq!(stats.Body.modules_loaded, 0);

		assert_eq!(stats.Body.active_instances, 0);
	}

	/// Asserts `CallWASMFunction` invokes a loaded module's exported `add`
	/// and returns its JSON-encoded result.
	#[tokio::test]
	async fn test_call_wasm_function_invokes_export() {
		// (module (func (export "add") (param i32 i32) (result i32)
		//   local.get 0 local.get 1 i32.add))
		let wasm:&[u8] = &[
			0x00, 0x61, 0x73, 0x6D, 0x01, 0x00, 0x00, 0x00, 0x01, 0x07, 0x01,

			0x60, 0x02, 0x7F, 0x7F, 0x01, 0x7F, 0x03, 0x02, 0x01, 0x00, 0x07,

			0x07, 0x01, 0x03, 0x61, 0x64, 0x64, 0x00, 0x00, 0x0A, 0x09, 0x01,

			0x07, 0x00, 0x20, 0x00, 0x20, 0x01, 0x6A, 0x0B,
		];

		let transport = WASMTransportImpl::new(true, 512, 30000).await.unwrap();

		transport.LoadModule("m", wasm).await.unwrap();

		let result = transport
			.CallWASMFunction(
				"m",

				"add",

				vec![
					Bytes::from(serde_json::json!(1).to_string()),

					Bytes::from(serde_json::json!(2).to_string()),
				],
			)
			.await
			.unwrap();

		assert_eq!(serde_json::from_slice::<i32>(&result).unwrap(), 3);
	}

	/// Asserts `CallWASMFunction` refuses an export the module does not have.
	#[tokio::test]
	async fn test_call_wasm_function_refuses_unknown_export() {
		let wasm:&[u8] = &[
			0x00, 0x61, 0x73, 0x6D, 0x01, 0x00, 0x00, 0x00, 0x01, 0x07, 0x01,

			0x60, 0x02, 0x7F, 0x7F, 0x01, 0x7F, 0x03, 0x02, 0x01, 0x00, 0x07,

			0x07, 0x01, 0x03, 0x61, 0x64, 0x64, 0x00, 0x00, 0x0A, 0x09, 0x01,

			0x07, 0x00, 0x20, 0x00, 0x20, 0x01, 0x6A, 0x0B,
		];

		let transport = WASMTransportImpl::new(true, 512, 30000).await.unwrap();

		transport.LoadModule("m", wasm).await.unwrap();

		assert!(
			transport.CallWASMFunction("m", "missing", vec![]).await.is_err()
		);
	}

	/// Asserts `GetWASMStats` aggregates the real per-function call counters
	/// and recorded durations instead of approximating them from transport
	/// messages.
	#[tokio::test]
	async fn test_get_wasm_stats_aggregates_recorded_calls() {
		let wasm:&[u8] = &[
			0x00, 0x61, 0x73, 0x6D, 0x01, 0x00, 0x00, 0x00, 0x01, 0x07, 0x01,

			0x60, 0x02, 0x7F, 0x7F, 0x01, 0x7F, 0x03, 0x02, 0x01, 0x00, 0x07,

			0x07, 0x01, 0x03, 0x61, 0x64, 0x64, 0x00, 0x00, 0x0A, 0x09, 0x01,

			0x07, 0x00, 0x20, 0x00, 0x20, 0x01, 0x6A, 0x0B,
		];

		let transport = WASMTransportImpl::new(true, 512, 30000).await.unwrap();

		transport.LoadModule("m", wasm).await.unwrap();

		for _ in 0..2 {
			transport
				.CallWASMFunction(
					"m",

					"add",

					vec![
						Bytes::from(serde_json::json!(1).to_string()),

						Bytes::from(serde_json::json!(2).to_string()),
					],
				)
				.await
				.unwrap();
		}

		let Recorded = {
			let Modules = transport.modules.lock().unwrap();

			Modules
				.get(&"m".to_string())
				.unwrap()
				.function_stats
				.get("add")
				.cloned()
				.unwrap()
		};

		assert_eq!(Recorded.call_count, 2);

		let stats = transport.GetWASMStats().await;

		assert_eq!(stats.Body.modules_loaded, 1);

		assert_eq!(stats.Body.active_instances, 1);

		assert_eq!(stats.Body.function_calls, 2);

		assert_eq!(
			stats.Body.total_execution_time_ms,

			Recorded.total_time_us / 1_000
		);
	}

	/// Asserts a failed call increments the per-function and transport error
	/// counters without incrementing the call count.
	#[tokio::test]
	async fn test_failed_call_increments_error_counters() {
		let wasm:&[u8] = &[
			0x00, 0x61, 0x73, 0x6D, 0x01, 0x00, 0x00, 0x00, 0x01, 0x07, 0x01,

			0x60, 0x02, 0x7F, 0x7F, 0x01, 0x7F, 0x03, 0x02, 0x01, 0x00, 0x07,

			0x07, 0x01, 0x03, 0x61, 0x64, 0x64, 0x00, 0x00, 0x0A, 0x09, 0x01,

			0x07, 0x00, 0x20, 0x00, 0x20, 0x01, 0x6A, 0x0B,
		];

		let transport = WASMTransportImpl::new(true, 512, 30000).await.unwrap();

		transport.LoadModule("m", wasm).await.unwrap();

		assert!(
			transport.CallWASMFunction("m", "missing", vec![]).await.is_err()
		);

		let (FailedErrors, FailedCalls) = {
			let Modules = transport.modules.lock().unwrap();

			let Failed = Modules
				.get(&"m".to_string())
				.unwrap()
				.function_stats
				.get("missing")
				.unwrap();

			(Failed.error_count, Failed.call_count)
		};

		assert_eq!(FailedErrors, 1);

		assert_eq!(FailedCalls, 0);

		{
			let Stats = transport.stats.read().await;

			assert_eq!(Stats.errors, 1);

			assert_eq!(Stats.messages_sent, 0);
		}

		assert_eq!(transport.GetWASMStats().await.Body.function_calls, 0);
	}

	/// Asserts loading the same module id twice is refused and leaves the
	/// first registration and its statistics intact.
	#[tokio::test]
	async fn test_load_module_refuses_duplicate_id_without_overwriting() {
		let wasm:&[u8] = &[
			0x00, 0x61, 0x73, 0x6D, 0x01, 0x00, 0x00, 0x00, 0x01, 0x07, 0x01,

			0x60, 0x02, 0x7F, 0x7F, 0x01, 0x7F, 0x03, 0x02, 0x01, 0x00, 0x07,

			0x07, 0x01, 0x03, 0x61, 0x64, 0x64, 0x00, 0x00, 0x0A, 0x09, 0x01,

			0x07, 0x00, 0x20, 0x00, 0x20, 0x01, 0x6A, 0x0B,
		];

		let transport = WASMTransportImpl::new(true, 512, 30000).await.unwrap();

		transport.LoadModule("m", wasm).await.unwrap();

		transport
			.CallWASMFunction(
				"m",

				"add",

				vec![
					Bytes::from(serde_json::json!(1).to_string()),

					Bytes::from(serde_json::json!(2).to_string()),
				],
			)
			.await
			.unwrap();

		assert!(transport.LoadModule("m", wasm).await.is_err());

		let stats = transport.GetWASMStats().await;

		assert_eq!(stats.Body.modules_loaded, 1);

		assert_eq!(stats.Body.active_instances, 1);

		assert_eq!(stats.Body.function_calls, 1);
	}

	/// Asserts the transport `send` path forwards every comma-separated
	/// base64 argument, so multi-parameter guest functions are callable
	/// through the wire format while a single blob stays one argument.
	#[tokio::test]
	async fn test_send_forwards_comma_separated_base64_arguments() {
		// (module (func (export "add") (param i32 i32) (result i32)
		//   local.get 0 local.get 1 i32.add))
		let wasm:&[u8] = &[
			0x00, 0x61, 0x73, 0x6D, 0x01, 0x00, 0x00, 0x00, 0x01, 0x07, 0x01,

			0x60, 0x02, 0x7F, 0x7F, 0x01, 0x7F, 0x03, 0x02, 0x01, 0x00, 0x07,

			0x07, 0x01, 0x03, 0x61, 0x64, 0x64, 0x00, 0x00, 0x0A, 0x09, 0x01,

			0x07, 0x00, 0x20, 0x00, 0x20, 0x01, 0x6A, 0x0B,
		];

		let transport = WASMTransportImpl::new(true, 512, 30000).await.unwrap();

		transport.LoadModule("m", wasm).await.unwrap();

		// `"1"` -> `MQ==`, `"2"` -> `Mg==`: the JSON-encoded i32 arguments.
		let response = transport.send(b"m:add:MQ==,Mg==").await.unwrap();

		assert_eq!(serde_json::from_slice::<i32>(&response).unwrap(), 3);

		// A single base64 blob is still exactly one argument: `add` needs two,
		// so the call must be refused rather than the blob being split.
		assert!(transport.send(b"m:add:MQ==").await.is_err());
	}

	use bytes::Bytes;

	use super::*;
}

use std::sync::Arc;

use crate::{
	Transport::{
		Channel::WASMTransport::{
			Contract::{
				FunctionCallStats::ContractFunctionCallStats as FunctionCallStats,
				WASMModuleInfo::ContractWASMModuleInfo as WASMModuleInfo,
			},
			ChannelWASMTransport as WASMTransportImpl,
		},
		Strategy::TransportStrategy::StrategyTransportStrategy as TransportStrategy,
	},
	WASM::Engine::{
		MemoryManager::EngineMemoryManager as MemoryManagerImpl,
		Runtime::{
			Contract::WASMConfig::WASMConfiguration as WASMConfig,
			EngineRuntime as WASMRuntime,
		},
	},
};
