//! # Host::Runtime::APIBridge::APIBridgeImpl::Methods::Dispatch::DispatchBuiltin::Window::QuickPickShow: dispatch `window.quickPick.show`
//!
//! ## Contract
//!
//! - Handles the built-in arm for `window.quickPick.show` in the original dispatch order;
//!   `DispatchBuiltin::Table` routes exactly these patterns to this leaf.
//!
//! ## Limits
//!
//! - One arm leaf only; pattern lookup and ordering live in `DispatchBuiltin::Table`.

/// Dispatch this built-in arm; returns the arm's original `Result<serde_json::Value>`.
pub(in crate::Host::Runtime::APIBridge) fn Fn<'a>(
	Bridge: &'a APIBridgeAPIBridgeImpl,

	extension_id: &'a str,

	method: &'a str,

	args: &'a [serde_json::Value],
) -> std::pin::Pin<
	Box<dyn std::future::Future<Output = Result<serde_json::Value>> + 'a>,
> {
	let Future: std::pin::Pin<
		Box<dyn std::future::Future<Output = Result<serde_json::Value>> + 'a>,
	> = Box::pin(async move {
		let Outcome: Result<serde_json::Value> = async move {
			let API = &Bridge.api;
			{
				let Handle = Arg_Str(args, 0, method)?;

				let Some((Kind, _, _, Data)) = Bridge.Handle_Info(&Handle) else {
					return Err(anyhow::anyhow!(
						"{}: unknown quick pick handle {}",
						method,
						Handle
					));
				};

				if Kind != "window.createQuickPick" {
					return Err(anyhow::anyhow!(
						"{}: handle {} is a {}, not a quick pick",
						method,
						Handle,
						Kind
					));
				}

				let State = Bridge
					.Handle_State_Get(&Handle)
					.unwrap_or_else(|| serde_json::json!({}));

				let Items = State
					.get("items")
					.and_then(serde_json::Value::as_array)
					.cloned()
					.unwrap_or_default();

				let Options = Data.get("options").cloned();

				let mut Selected = None;

				if !Items.is_empty() {
					Selected = API
						.window
						.ShowQuickPickItems(Items, Options)
						.await
						.map_err(|e| anyhow::anyhow!("{}", e))?;
				}

				let _ = Bridge.Handle_State_Update(&Handle, move |State| {
					if let Some(Object) = State.as_object_mut() {
						let _ = Object.insert(
							"visible".to_string(),
							serde_json::json!(true),
						);

						if let Some(Selected) = Selected {
							let _ = Object.insert(
								"selectedItems".to_string(),
								serde_json::json!([Selected]),
							);
						}
					}
				});

				Ok(Bridge
					.Handle_State_Get(&Handle)
					.unwrap_or_else(|| serde_json::json!({})))
			}
		}
		.await;

		Outcome
	});

	Future
}

use anyhow::Result;

use crate::Host::Runtime::APIBridge::APIBridgeImpl::APIBridgeAPIBridgeImpl;
use crate::Host::Runtime::APIBridge::Arguments::Scalar::Arg_Str::Fn as Arg_Str;
