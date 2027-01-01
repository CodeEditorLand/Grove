//! # WASM::Bridge::FunctionExport::Test: function export tests
//!
//! ## Contract
//!
//! - Covers export manager creation, registration, unregistration, defaults,
//!   signature conversion and JSON ABI conversions.
//! - `MUST NOT` ship: the module compiles only under `#[cfg(test)]`.
//!
//! ## Limits
//!
//! - No test here instantiates a guest or calls an exported wrapper.

#[cfg(test)]
mod Test {
	/// Asserts a fresh export manager has no registered functions.
	#[tokio::test]
	async fn test_function_export_creation() {
		assert_eq!(
			FunctionExportImpl::new(Arc::new(HostBridgeImpl::new()))
				.GetFunctionNames()
				.await
				.len(),
			0
		);
	}

	/// Asserts registering a function adds it to the registry.
	#[tokio::test]
	async fn test_register_function() {
		let export = FunctionExportImpl::new(Arc::new(HostBridgeImpl::new()));

		let result: anyhow::Result<()> = export
			.RegisterFunction(
				"echo",
				FunctionSignature {
					is_async: false,

					name: "echo".to_string(),

					param_types: vec![ParamType::I32],

					return_type: Some(ReturnType::I32),
				},
				|args: Vec<bytes::Bytes>| {
					Ok(args.get(0).cloned().unwrap_or(bytes::Bytes::new()))
				},
			)
			.await;

		assert!(result.is_ok());

		assert_eq!(export.GetFunctionNames().await.len(), 1);
	}

	/// Asserts unregistering a known function reports `true` and removes it.
	#[tokio::test]
	async fn test_unregister_function() {
		let export = FunctionExportImpl::new(Arc::new(HostBridgeImpl::new()));

		let _: anyhow::Result<()> = export
			.RegisterFunction(
				"test",
				FunctionSignature {
					is_async: false,

					name: "test".to_string(),

					param_types: vec![ParamType::I32],

					return_type: Some(ReturnType::I32),
				},
				|_: Vec<bytes::Bytes>| Ok(bytes::Bytes::new()),
			)
			.await;

		let result: bool = export.UnregisterFunction("test").await.unwrap();

		assert!(result);

		assert_eq!(export.GetFunctionNames().await.len(), 0);
	}

	/// Asserts the default export config enables export and allows 1000
	/// functions.
	#[test]
	fn test_export_config_default() {
		let config = ExportConfig::default();

		assert_eq!(config.auto_export, true);

		assert_eq!(config.max_functions, 1000);
	}

	/// Asserts a default `FunctionStats` starts at zero calls and errors.
	#[test]
	fn test_function_stats_default() {
		let stats = FunctionStatsRow::From_Body(
			String::from("Grove.FunctionStats"),
			FunctionStats::default(),
		);

		assert_eq!(stats.Body.call_count, 0);

		assert_eq!(stats.Body.error_count, 0);
	}

	/// The FunctionExport ABI maps every `ParamType`/`ReturnType` variant to
	/// its wasmtime value type, with `Void`/`None` producing no result.
	fn ValTypeNames(Types: &[wasmtime::ValType]) -> Vec<String> {
		Types.iter().map(|Each| format!("{Each:?}").to_uppercase()).collect()
	}

	#[test]
	fn test_wasmtime_types_from_signature() {
		let Signature = FunctionSignature {
			is_async: false,

			name: "abi".to_string(),

			param_types: vec![
				ParamType::I32,
				ParamType::Ptr,
				ParamType::Length,
				ParamType::I64,
				ParamType::F32,
				ParamType::F64,
			],

			return_type: Some(ReturnType::I64),
		};

		let (Params, Results) =
			FunctionExportImpl::WasmtimeTypesFromSignature(&Signature);

		assert_eq!(
			ValTypeNames(&Params),
			vec!["I32", "I32", "I32", "I64", "F32", "F64",]
		);

		assert_eq!(ValTypeNames(&Results), vec!["I64"]);

		for (Return, Expected) in [
			(Some(ReturnType::I32), vec!["I32"]),
			(Some(ReturnType::I64), vec!["I64"]),
			(Some(ReturnType::F32), vec!["F32"]),
			(Some(ReturnType::F64), vec!["F64"]),
			(Some(ReturnType::String), vec!["I32"]),
			(Some(ReturnType::Void), Vec::new()),
			(None, Vec::new()),
		] {
			let Signature = FunctionSignature {
				is_async: false,

				name: "return".to_string(),

				param_types: Vec::new(),

				return_type: Return,
			};

			let (_, Results) =
				FunctionExportImpl::WasmtimeTypesFromSignature(&Signature);

			assert_eq!(ValTypeNames(&Results), Expected, "{Return:?}");
		}
	}

	/// The ABI JSON conversions accept numbers and booleans and refuse other
	/// JSON values.
	#[test]
	fn test_json_abi_conversions() {
		assert_eq!(JSONToI32(&serde_json::json!(7)).unwrap(), 7);

		assert_eq!(JSONToI32(&serde_json::json!(true)).unwrap(), 1);

		assert_eq!(JSONToI32(&serde_json::json!(false)).unwrap(), 0);

		assert_eq!(JSONToI32(&serde_json::json!(2.9)).unwrap(), 2);

		assert!(JSONToI32(&serde_json::json!("7")).is_err());

		assert_eq!(
			JSONToI64(&serde_json::json!(9_000_000_000i64)).unwrap(),
			9_000_000_000
		);

		assert_eq!(JSONToI64(&serde_json::json!(true)).unwrap(), 1);

		assert!(JSONToI64(&serde_json::json!("7")).is_err());

		assert_eq!(JSONToF64(&serde_json::json!(1.5)).unwrap(), 1.5);

		assert_eq!(JSONToF64(&serde_json::json!(true)).unwrap(), 1.0);

		assert!(JSONToF64(&serde_json::json!("1.5")).is_err());
	}

	use std::sync::Arc;

	use crate::WASM::Bridge::{
		FunctionExport::{
			BridgeFunctionExport as FunctionExportImpl,
			Contract::{
				ExportConfig::ExportConfiguration as ExportConfig,
				FunctionStats::{
					ContractFunctionStats as FunctionStats,
					FunctionStatsRow,
				},
			},
			Support::{
				JSONToF64::Fn as JSONToF64,
				JSONToI32::Fn as JSONToI32,
				JSONToI64::Fn as JSONToI64,
			},
		},
		HostBridge::{
			BridgeHostBridge as HostBridgeImpl,
			Contract::Signature::{
				FunctionSignature::SignatureFunctionSignature as FunctionSignature,
				ParamType::SignatureParamType as ParamType,
				ReturnType::SignatureReturnType as ReturnType,
			},
		},
	};
}
