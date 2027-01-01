//! # Host::Runtime::APIBridge::Test: API bridge tests
//!
//! ## Contract
//!
//! - Covers built-in method registration and `Call`, bridge creation stats,
//!   context creation, method registration, request shape, selection defaults,
//!   the multi-owner provider registration registry (recording, pruning one
//!   owner without disturbing the others, and `RemoveExtension` cleanup) and
//!   the multi-owner command registry (shared command ids survive one owner's
//!   handle disposal and are pruned when the last owner disposes).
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

		let Rows =
			crate::Host::Runtime::APIBridge::APIBridgeImpl::Methods::Registration::BuiltinMethods::Rows();

		assert_eq!(Names.len(), Rows.len());

		for Row in Rows {
			assert!(
				Names.contains(&Row.Name.to_string()),
				"built-in `{}` is registered",
				Row.Name
			);
		}

		let Response = Bridge
			.Call(APICallRequest {
				api_method: "env.appName".to_string(),

				arguments: Vec::new(),

				correlation_id: None,

				extension_id: "test".to_string(),
			})
			.await
			.expect("call");

		assert!(Response.success);

		assert_eq!(Response.data, Some(serde_json::json!("VS Code")));

		let Configuration = Bridge
			.Call(APICallRequest {
				api_method: "workspace.getConfiguration".to_string(),

				arguments: vec![serde_json::json!("editor")],

				correlation_id: None,

				extension_id: "test".to_string(),
			})
			.await
			.expect("configuration call");

		assert!(Configuration.success);

		assert!(Configuration.data.unwrap_or_default().is_object());

		assert!(
			Bridge
				.Call(APICallRequest {
					api_method: "commands.registerCommand".to_string(),

					arguments: vec![serde_json::json!("water.command")],

					correlation_id: None,

					extension_id: "test".to_string(),
				})
				.await
				.expect("register call")
				.success
		);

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
					api_method: "no.such.method".to_string(),

					arguments: Vec::new(),

					correlation_id: None,

					extension_id: "test".to_string(),
				})
				.await
				.expect("call")
				.success
		);
	}

	/// Every built-in method row names exactly one `DispatchBuiltin` match arm
	/// and every arm names a row, so the typed owner cannot drift from the
	/// dispatcher and no hand list can reappear beside it.
	#[test]
	fn builtin_rows_match_dispatch_arms() {
		use crate::Host::Runtime::APIBridge::APIBridgeImpl::Methods::Registration::BuiltinMethods;

		BuiltinMethods::Validate(&BuiltinMethods::Const)
			.expect("built-in rows validate");

		let Rows = BuiltinMethods::Rows();

		let Dispatch =
			include_str!("APIBridgeImpl/Methods/Dispatch/DispatchBuiltin.rs");

		let mut Arms: Vec<String> = Vec::new();

		for Line in Dispatch.lines() {
			let Some(Rest) = Line.strip_prefix("\t\t\t") else {
				continue;
			};

			// Match arms sit at exactly three tabs; indented literal lines
			// inside arm bodies are data, not arm names.
			if Rest.starts_with('\t') {
				continue;
			}

			let Rest = Rest.trim_start();

			if !(Rest.starts_with('"') || Rest.starts_with('|')) {
				continue;
			}

			let Rest = Rest.strip_prefix('|').unwrap_or(Rest).trim_start();

			let mut Parts = Rest.split('"');

			let _ = Parts.next();

			while let Some(Name) = Parts.next() {
				if Parts.next().is_none() {
					break;
				}

				Arms.push(Name.to_string());
			}
		}

		for Row in Rows {
			assert!(
				Arms.iter().any(|Arm| Arm == Row.Name),
				"built-in method `{}` has no DispatchBuiltin arm",
				Row.Name
			);
		}

		for Arm in &Arms {
			assert!(
				Rows.iter().any(|Row| Row.Name == Arm.as_str()),
				"DispatchBuiltin arm `{Arm}` has no built-in method row"
			);
		}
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

		let result: Result<()> = bridge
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

		let methods: Vec<APIMethodInfo> = bridge.GetMethods().await;

		assert!(methods.iter().any(|m| m.name == "test.method"));
	}

	#[tokio::test]
	async fn test_api_call_request() {
		let request = APICallRequest {
			api_method: "test.method".to_string(),

			arguments: vec![serde_json::json!("arg1")],

			correlation_id: Some("test-id".to_string()),

			extension_id: "test.ext".to_string(),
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

	/// Asserts provider routing keeps every registering extension: a later
	/// registration does not overwrite an earlier one, re-recording the same
	/// extension is idempotent, removing the latest owner leaves the earlier
	/// one routable, and the key is pruned when its last owner leaves.
	#[tokio::test]
	async fn test_provider_registrations_keep_other_extensions_routable() {
		let Bridge = APIBridgeImpl::new();

		let Method = "languages.registerCompletionItemProvider";

		let Key = format!("{}:rust", Method);

		Bridge.RecordProviderRegistration("ext.a", Method, "rust");

		Bridge.RecordProviderRegistration("ext.b", Method, "rust");

		assert_eq!(
			Bridge.provider_registrations.get_cloned(&Key),
			Some(vec!["ext.a".to_string(), "ext.b".to_string()]),
			"both owners must be retained, most recent last"
		);

		// Re-recording the same extension under the same key is idempotent.
		Bridge.RecordProviderRegistration("ext.b", Method, "rust");

		assert_eq!(
			Bridge.provider_registrations.get_cloned(&Key).unwrap().len(),
			2
		);

		// Removing the latest owner keeps the earlier owner routable.
		Bridge.RemoveProviderRegistration(Method, "rust", "ext.b");

		assert_eq!(
			Bridge.provider_registrations.get_cloned(&Key),
			Some(vec!["ext.a".to_string()])
		);

		// Removing a non-owner is a no-op and must not disturb the owner.
		Bridge.RemoveProviderRegistration(Method, "rust", "ext.c");

		assert_eq!(
			Bridge.provider_registrations.get_cloned(&Key),
			Some(vec!["ext.a".to_string()])
		);

		// Removing the last owner prunes the key entirely.
		Bridge.RemoveProviderRegistration(Method, "rust", "ext.a");

		assert!(Bridge.provider_registrations.get_cloned(&Key).is_none());
	}

	/// Asserts deactivating one extension prunes only its provider routes and
	/// leaves providers other extensions registered under the same key.
	#[tokio::test]
	async fn test_remove_extension_prunes_only_its_provider_routes() {
		let Bridge = APIBridgeImpl::new();

		let Method = "window.registerTreeDataProvider";

		let SharedKey = format!("{}:views.shared", Method);

		let OnlyAKey = format!("{}:views.only-a", Method);

		Bridge.RecordProviderRegistration("ext.a", Method, "views.shared");

		Bridge.RecordProviderRegistration("ext.b", Method, "views.shared");

		Bridge.RecordProviderRegistration("ext.a", Method, "views.only-a");

		assert_eq!(Bridge.RemoveExtension("ext.a"), 2);

		assert_eq!(
			Bridge.provider_registrations.get_cloned(&SharedKey),
			Some(vec!["ext.b".to_string()]),
			"the other extension's route under the shared key must survive"
		);

		assert!(Bridge.provider_registrations.get_cloned(&OnlyAKey).is_none());
	}

	/// Registers `commands.registerCommand` through the bridge for one
	/// extension and returns the handle id it minted.
	async fn RegisterCommandFor(
		Bridge: &APIBridgeImpl,

		ExtensionID: &str,

		CommandID: &str,
	) -> String {
		let Response = Bridge
			.Call(APICallRequest {
				api_method: "commands.registerCommand".to_string(),

				arguments: vec![serde_json::json!(CommandID)],

				correlation_id: None,

				extension_id: ExtensionID.to_string(),
			})
			.await
			.expect("register command call");

		assert!(Response.success, "command registration must succeed");

		Response.data.expect("handle data")["handle"]
			.as_str()
			.expect("handle string")
			.to_string()
	}

	/// Disposes one bridge handle through the `api.dispose` built-in.
	async fn DisposeThroughBridge(
		Bridge: &APIBridgeImpl,

		ExtensionID: &str,

		Handle: &str,
	) {
		assert!(
			Bridge
				.Call(APICallRequest {
					api_method: "api.dispose".to_string(),

					arguments: vec![serde_json::json!(Handle)],

					correlation_id: None,

					extension_id: ExtensionID.to_string(),
				})
				.await
				.expect("dispose call")
				.success,
			"dispose must succeed"
		);
	}

	/// Asserts a shared command id keeps every registering extension: both
	/// owners are retained, disposing the latest one leaves the earlier owner
	/// and the local marker in place, and disposing the last owner prunes the
	/// id.
	#[tokio::test]
	async fn test_command_registrations_keep_other_extensions_routable() {
		let Bridge = APIBridgeImpl::new();

		let CommandID = "shared.command";

		let AHandle = RegisterCommandFor(&Bridge, "ext.a", CommandID).await;

		let BHandle = RegisterCommandFor(&Bridge, "ext.b", CommandID).await;

		assert_eq!(
			Bridge.command_registrations.get_cloned(&CommandID.to_string()),
			Some(vec!["ext.a".to_string(), "ext.b".to_string()]),
			"both owners must be retained, most recent last"
		);

		assert!(
			Bridge
				.GetBridgeCommands()
				.iter()
				.any(|ID| ID.as_str() == CommandID)
		);

		// Disposing the latest owner must not clobber the earlier owner's
		// command registration or remove its local marker.
		DisposeThroughBridge(&Bridge, "ext.b", &BHandle).await;

		assert_eq!(
			Bridge.command_registrations.get_cloned(&CommandID.to_string()),
			Some(vec!["ext.a".to_string()])
		);

		assert!(
			Bridge
				.GetBridgeCommands()
				.iter()
				.any(|ID| ID.as_str() == CommandID),
			"the shared command must stay listed while an owner remains"
		);

		// Disposing the last owner prunes the command id and its marker.
		DisposeThroughBridge(&Bridge, "ext.a", &AHandle).await;

		assert!(
			Bridge
				.command_registrations
				.get_cloned(&CommandID.to_string())
				.is_none()
		);

		assert!(
			!Bridge
				.GetBridgeCommands()
				.iter()
				.any(|ID| ID.as_str() == CommandID),
			"the command must be pruned once its last owner disposes"
		);
	}

	/// Asserts deactivating one extension prunes only its command routes and
	/// keeps a command another extension registered under the same id.
	#[tokio::test]
	async fn test_remove_extension_prunes_only_its_command_routes() {
		let Bridge = APIBridgeImpl::new();

		let SharedCommand = "shared.command";

		let OnlyACommand = "only.a.command";

		let _AHandle =
			RegisterCommandFor(&Bridge, "ext.a", SharedCommand).await;

		let _BHandle =
			RegisterCommandFor(&Bridge, "ext.b", SharedCommand).await;

		let _OnlyAHandle =
			RegisterCommandFor(&Bridge, "ext.a", OnlyACommand).await;

		Bridge.RemoveExtension("ext.a");

		assert_eq!(
			Bridge.command_registrations.get_cloned(&SharedCommand.to_string()),
			Some(vec!["ext.b".to_string()]),
			"the other extension's command under the shared id must survive"
		);

		assert!(
			Bridge
				.command_registrations
				.get_cloned(&OnlyACommand.to_string())
				.is_none()
		);

		assert!(
			Bridge
				.GetBridgeCommands()
				.iter()
				.any(|ID| ID.as_str() == SharedCommand)
		);

		assert!(
			!Bridge
				.GetBridgeCommands()
				.iter()
				.any(|ID| ID.as_str() == OnlyACommand)
		);
	}

	/// A tree provider registered through `window.createTreeView` is still
	/// resolvable when Mountain asks for `$provideTreeChildren` through the
	/// `window.registerTreeDataProvider` route, and vice versa.
	#[test]
	fn test_provider_owner_falls_back_between_tree_registration_methods() {
		let Bridge = APIBridgeImpl::new();

		Bridge.RecordProviderRegistration(
			"ext.tree",
			"window.createTreeView",
			"views.one",
		);

		assert_eq!(
			Bridge
				.Provider_Owner("window.registerTreeDataProvider", "views.one"),
			Some("ext.tree".to_string())
		);

		Bridge.RecordProviderRegistration(
			"ext.other",
			"window.registerTreeDataProvider",
			"views.two",
		);

		assert_eq!(
			Bridge.Provider_Owner("window.createTreeView", "views.two"),
			Some("ext.other".to_string())
		);

		assert_eq!(
			Bridge.Provider_Owner(
				"window.registerTreeDataProvider",
				"views.missing"
			),
			None
		);
	}

	/// Creating a tree view through the bridge records a provider route that
	/// the tree-children callback resolves.
	#[tokio::test]
	async fn test_create_tree_view_registers_routable_provider() {
		let Bridge = APIBridgeImpl::new();

		assert!(
			Bridge
				.Call(APICallRequest {
					api_method: "window.createTreeView".to_string(),

					arguments: vec![
						serde_json::json!("views.one"),
						serde_json::json!({ "canSelectMany": true }),
					],

					correlation_id: None,

					extension_id: "ext.tree".to_string(),
				})
				.await
				.expect("create tree view call")
				.success,
			"createTreeView must succeed"
		);

		assert_eq!(
			Bridge
				.Provider_Owner("window.registerTreeDataProvider", "views.one"),
			Some("ext.tree".to_string())
		);
	}

	/// Provider registrations whose VS Code API takes no id derive a key from
	/// the provider/options object instead of failing on a missing string.
	#[tokio::test]
	async fn test_object_only_provider_registrations_derive_id() {
		let Bridge = APIBridgeImpl::new();

		for Method in [
			"window.registerUriHandler",
			"window.registerFileDecorationProvider",
			"window.registerTerminalLinkProvider",
			"window.createTextEditorDecorationType",
		] {
			let Response = Bridge
				.Call(APICallRequest {
					api_method: Method.to_string(),

					arguments: vec![
						serde_json::json!({ "callback": "provider" }),
					],

					correlation_id: None,

					extension_id: "ext.provider".to_string(),
				})
				.await
				.expect("provider registration call");

			assert!(
				Response.success,
				"{} must succeed with an object argument",
				Method
			);

			assert!(
				Response
					.data
					.expect("handle data")
					.get("handle")
					.and_then(serde_json::Value::as_str)
					.is_some(),
				"{} must return a handle",
				Method
			);
		}
	}

	/// `window.createTerminal` accepts a `TerminalOptions` object as its first
	/// argument; its name and shell path must not be replaced by defaults.
	#[tokio::test]
	async fn test_create_terminal_reads_options_object() {
		let Bridge = APIBridgeImpl::new();

		let Response = Bridge
			.Call(APICallRequest {
				api_method: "window.createTerminal".to_string(),

				arguments: vec![serde_json::json!({
					"name": "build",
					"shellPath": "pwsh",
				})],

				correlation_id: None,

				extension_id: "ext.terminal".to_string(),
			})
			.await
			.expect("create terminal call");

		assert!(Response.success, "createTerminal must succeed");

		let Data = Response.data.expect("terminal handle data");

		assert_eq!(G!(Data |> Key("name") |> Texted), Some("build"));

		assert_eq!(G!(Data |> Key("shell") |> Texted), Some("pwsh"));
	}

	use anyhow::Result;

	use crate::Host::Runtime::APIBridge::{
		APIBridgeImpl::APIBridgeAPIBridgeImpl as APIBridgeImpl,
		Contract::{
			APICallRequest::ContractAPICallRequest as APICallRequest,
			APIMethodInfo::ContractAPIMethodInfo as APIMethodInfo,
		},
		Session::Selection::SessionSelection as Selection,
	};
}
