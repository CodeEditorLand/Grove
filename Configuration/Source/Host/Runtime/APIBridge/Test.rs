//! # Host::Runtime::APIBridge::Test: API bridge tests
//!
//! ## Contract
//!
//! - Covers built-in method registration and `Call`, bridge creation stats,
//!   context creation, method registration, request shape and selection
//!   defaults.
//! - `MUST NOT` ship: the module compiles only under `#[cfg(test)]`.
//!
//! ## Limits
//!
//! - No test here exercises the transport or event dispatcher wiring.

#[cfg(test)]
mod Test {

	/// Built-in methods are registered and answer through `Call`; an unknown
	/// method is refused with `success: false`.
	#[tokio::test]
	async fn BuiltinMethodsAnswer() {
		let Bridge = APIBridgeImpl::new();

		let Names = Bridge
			.GetMethods()
			.await
			.into_iter()
			.map(|M| M.name)
			.collect::<Vec<_>>();

		assert!(Names.contains(&"env.appName".to_string()));

		assert!(Names.contains(&"extensions.all".to_string()));

		assert!(Names.contains(&"workspace.getConfiguration".to_string()));

		assert!(Names.contains(&"commands.registerCommand".to_string()));

		assert!(Names.contains(&"window.showQuickPick".to_string()));

		assert!(Names.contains(&"languages.match".to_string()));

		let Response = Bridge
			.Call(APICallRequest {
				api_method:"env.appName".to_string(),

				arguments:Vec::new(),

				correlation_id:None,

				extension_id:"test".to_string(),
			})
			.await
			.expect("call");

		assert!(Response.success);

		assert_eq!(Response.data, Some(serde_json::json!("VS Code")));

		let Configuration = Bridge
			.Call(APICallRequest {
				api_method:"workspace.getConfiguration".to_string(),

				arguments:vec![serde_json::json!("editor")],

				correlation_id:None,

				extension_id:"test".to_string(),
			})
			.await
			.expect("configuration call");

		assert!(Configuration.success);

		assert!(Configuration.data.unwrap_or_default().is_object());

		let Commands = Bridge
			.Call(APICallRequest {
				api_method:"commands.registerCommand".to_string(),

				arguments:vec![serde_json::json!("water.command")],

				correlation_id:None,

				extension_id:"test".to_string(),
			})
			.await
			.expect("register call");

		assert!(Commands.success);

		assert!(
			Bridge
				.GetMethods()
				.await
				.iter()
				.any(|M| M.name == "commands.registerCommand")
		);

		assert!(
			!Bridge
				.Call(APICallRequest {
					api_method:"no.such.method".to_string(),

					arguments:Vec::new(),

					correlation_id:None,

					extension_id:"test".to_string(),
				})
				.await
				.expect("call")
				.success
		);
	}

	#[tokio::test]
	async fn test_api_bridge_creation() {
		let bridge = APIBridgeImpl::new();

		let stats = bridge.stats().await;

		assert_eq!(stats.total_calls, 0);

		assert_eq!(stats.successful_calls, 0);
	}

	#[tokio::test]
	async fn test_context_creation() {
		let bridge = APIBridgeImpl::new();

		let context = bridge.CreateContext("test.ext").await.unwrap();

		assert_eq!(context.extension_id, "test.ext");

		assert!(!context.context_id.is_empty());
	}

	#[tokio::test]
	async fn test_method_registration() {
		let bridge = APIBridgeImpl::new();

		let result:Result<()> = bridge
			.RegisterMethod(
				"test.method",
				"Test method",
				None,
				None,
				false,
				None,
			)
			.await;

		assert!(result.is_ok());

		let methods:Vec<APIMethodInfo> = bridge.GetMethods().await;

		assert!(methods.iter().any(|m| m.name == "test.method"));
	}

	#[tokio::test]
	async fn test_api_call_request() {
		let request = APICallRequest {
			api_method:"test.method".to_string(),

			arguments:vec![serde_json::json!("arg1")],

			correlation_id:Some("test-id".to_string()),

			extension_id:"test.ext".to_string(),
		};

		assert_eq!(request.extension_id, "test.ext");

		assert_eq!(request.api_method, "test.method");

		assert_eq!(request.arguments.len(), 1);
	}

	#[test]
	fn test_selection_default() {
		let selection = Selection::default();

		assert_eq!(selection.start_line, 0);

		assert_eq!(selection.end_line, 0);
	}

	use anyhow::Result;

	use crate::Host::Runtime::APIBridge::{
		APIBridgeImpl::Struct as APIBridgeImpl,
		Contract::{
			APICallRequest::Struct as APICallRequest,
			APIMethodInfo::Struct as APIMethodInfo,
		},
		Session::Selection::Struct as Selection,
	};
}
