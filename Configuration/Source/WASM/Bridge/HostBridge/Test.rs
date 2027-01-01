//! # WASM::Bridge::HostBridge::Test: host bridge tests
//!
//! ## Contract
//!
//! - Covers function signatures, host function registration, serialization,
//!   argument marshalling, message round-trips and async callbacks.
//! - `MUST NOT` ship: the module compiles only under `#[cfg(test)]`.
//!
//! ## Limits
//!
//! - No test here calls a real guest instance.

#[cfg(test)]
mod Test {
	/// Asserts a `FunctionSignature` keeps its name and parameter list.
	#[test]
	fn test_function_signature_creation() {
		let signature = FunctionSignature {
			is_async: false,

			name: "test_func".to_string(),

			param_types: vec![ParamType::I32, ParamType::Ptr],

			return_type: Some(ReturnType::I32),
		};

		assert_eq!(signature.name, "test_func");

		assert_eq!(signature.param_types.len(), 2);
	}

	/// Asserts a fresh bridge has no registered host functions.
	#[tokio::test]
	async fn test_host_bridge_creation() {
		assert_eq!(HostBridgeImpl::new().GetHostFunctions().await.len(), 0);
	}

	/// Asserts registering a host function adds it to the registry.
	#[tokio::test]
	async fn test_register_host_function() {
		let bridge = HostBridgeImpl::new();

		assert!(
			bridge
				.RegisterHostFunction(
					"echo",
					FunctionSignature {
						is_async: false,

						name: "echo".to_string(),

						param_types: vec![ParamType::I32],

						return_type: Some(ReturnType::I32),
					},
					|args| Ok(args[0].clone())
				)
				.await
				.is_ok()
		);

		assert_eq!(bridge.GetHostFunctions().await.len(), 1);
	}

	/// Asserts serialization and deserialization round-trip a vector.
	#[test]
	fn test_serialize_deserialize() {
		let data = vec![1, 2, 3, 4, 5];

		let bytes = SerializeToBytes(&data).unwrap();

		let recovered: Vec<i32> = DeserializeFromBytes(&bytes).unwrap();

		assert_eq!(data, recovered);
	}

	/// Asserts `MarshalArgs` accepts JSON-encoded numbers.
	#[test]
	fn test_marshal_unmarshal() {
		// Test that marshaling works (we don't assert on exact type conversion)
		let marshaled = MarshalArgs(vec![
			SerializeToBytes(&42i32).unwrap(),
			SerializeToBytes(&3.14f64).unwrap(),
		]);

		assert!(marshaled.is_ok());
	}

	/// Asserts `MarshalArgs` maps booleans to `I32` 0/1, floats to `F64`
	/// and refuses a string naming its JSON type.
	#[test]
	fn test_marshal_bool_float_and_refusal() {
		let Marshaled = MarshalArgs(vec![
			SerializeToBytes(&true).unwrap(),
			SerializeToBytes(&false).unwrap(),
			SerializeToBytes(&1.5f64).unwrap(),
		])
		.unwrap();

		assert_eq!(Marshaled.len(), 3);

		assert!(matches!(Marshaled[0], wasmtime::Val::I32(1)));

		assert!(matches!(Marshaled[1], wasmtime::Val::I32(0)));

		match Marshaled[2] {
			wasmtime::Val::F64(Bits) => assert_eq!(f64::from_bits(Bits), 1.5),

			_ => panic!("expected F64"),
		}

		// UnmarshalReturn reads the raw bits back as a JSON float.
		let Back =
			UnmarshalReturn(wasmtime::Val::F64(1.5f64.to_bits())).unwrap();

		assert_eq!(serde_json::from_slice::<f64>(&Back).unwrap(), 1.5);

		let Refused = MarshalArgs(vec![SerializeToBytes(&"text").unwrap()]);

		assert!(Refused.is_err());

		assert!(Refused.unwrap_err().to_string().contains("string"));
	}

	/// Asserts a message sent to WASM is received on the WASM side.
	#[tokio::test]
	async fn test_send_to_wasm_roundtrip() {
		let bridge = HostBridgeImpl::new();

		bridge
			.SendToWASM(WASMMessage {
				args: vec![],
				function: "ping".to_string(),
			})
			.await
			.unwrap();

		assert_eq!(bridge.ReceiveToWASM().await.unwrap().function, "ping");
	}

	/// Asserts a message pushed from WASM is received by the host.
	#[tokio::test]
	async fn test_receive_from_wasm() {
		let mut bridge = HostBridgeImpl::new();

		bridge
			.SendFromWASM(WASMMessage {
				args: vec![],
				function: "pong".to_string(),
			})
			.unwrap();

		assert_eq!(bridge.ReceiveFromWASM().await.unwrap().function, "pong");
	}

	/// Asserts an async callback's response reaches the awaiting host.
	#[tokio::test]
	async fn test_async_callback_delivers_response() {
		let bridge = HostBridgeImpl::new();

		let (callback, token) =
			bridge.CreateAsyncCallback("m1".to_string()).await;

		let Sender = tokio::spawn(async move {
			callback
				.send(HostResponse {
					data: Some(Bytes::from_static(b"ok")),
					error: None,
					message_id: "m1".to_string(),
					success: true,
				})
				.await
				.unwrap();
		});

		let response = bridge.AwaitResponse(token).await.unwrap();

		Sender.await.unwrap();

		assert!(response.success);

		assert_eq!(response.data.unwrap(), Bytes::from_static(b"ok"));
	}

	use bytes::Bytes;

	use crate::WASM::Bridge::HostBridge::{
		BridgeHostBridge as HostBridgeImpl,
		Codec::{
			DeserializeFromBytes::Fn as DeserializeFromBytes,
			MarshalArgs::Fn as MarshalArgs,
			SerializeToBytes::Fn as SerializeToBytes,
			UnmarshalReturn::Fn as UnmarshalReturn,
		},
		Contract::{
			Message::{
				HostResponse::MessageHostResponse as HostResponse,
				WASMMessage::MessageWASMMessage as WASMMessage,
			},
			Signature::{
				FunctionSignature::SignatureFunctionSignature as FunctionSignature,
				ParamType::SignatureParamType as ParamType,
				ReturnType::SignatureReturnType as ReturnType,
			},
		},
	};
}
