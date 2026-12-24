//! # Transport::Channel::WASMTransport::Test: WASM transport tests
//!
//! ## Contract
//!
//! - Covers transport creation, function call stats, close state, stats
//!   snapshot and function-call refusals.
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

		let transport = result.unwrap();

		// WASM transport should always be connected
		assert!(transport.IsConnected());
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

		assert_eq!(stats.modules_loaded, 0);

		assert_eq!(stats.active_instances, 0);
	}

	/// Asserts `CallWASMFunction` invokes a loaded module's exported `add`
	/// and returns its JSON-encoded result.
	#[tokio::test]
	async fn test_call_wasm_function_invokes_export() {
		// (module (func (export "add") (param i32 i32) (result i32)
		//   local.get 0 local.get 1 i32.add))
		let wasm:&[u8] = &[
			0x00, 0x61, 0x73, 0x6d, 0x01, 0x00, 0x00, 0x00, 0x01, 0x07, 0x01,
			0x60, 0x02, 0x7f, 0x7f, 0x01, 0x7f, 0x03, 0x02, 0x01, 0x00, 0x07,
			0x07, 0x01, 0x03, 0x61, 0x64, 0x64, 0x00, 0x00, 0x0a, 0x09, 0x01,
			0x07, 0x00, 0x20, 0x00, 0x20, 0x01, 0x6a, 0x0b,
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
			0x00, 0x61, 0x73, 0x6d, 0x01, 0x00, 0x00, 0x00, 0x01, 0x07, 0x01,
			0x60, 0x02, 0x7f, 0x7f, 0x01, 0x7f, 0x03, 0x02, 0x01, 0x00, 0x07,
			0x07, 0x01, 0x03, 0x61, 0x64, 0x64, 0x00, 0x00, 0x0a, 0x09, 0x01,
			0x07, 0x00, 0x20, 0x00, 0x20, 0x01, 0x6a, 0x0b,
		];

		let transport = WASMTransportImpl::new(true, 512, 30000).await.unwrap();

		transport.LoadModule("m", wasm).await.unwrap();

		let result = transport
			.CallWASMFunction("m", "missing", vec![])
			.await;

		assert!(result.is_err());
	}

	use super::*;

	use bytes::Bytes;
}

use std::sync::Arc;

use crate::{
	Transport::{
		Channel::WASMTransport::{
			Contract::{
				FunctionCallStats::Struct as FunctionCallStats,
				WASMModuleInfo::Struct as WASMModuleInfo,
			},
			Struct as WASMTransportImpl,
		},
		Strategy::TransportStrategy::Trait as TransportStrategy,
	},
	WASM::Engine::{
		MemoryManager::Struct as MemoryManagerImpl,
		Runtime::{
			Contract::WASMConfig::Struct as WASMConfig,
			Struct as WASMRuntime,
		},
	},
};
