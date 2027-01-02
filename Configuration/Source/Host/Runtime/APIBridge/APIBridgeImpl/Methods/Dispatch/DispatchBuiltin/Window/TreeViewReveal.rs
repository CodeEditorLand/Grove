//! # Host::Runtime::APIBridge::APIBridgeImpl::Methods::Dispatch::DispatchBuiltin::Window::TreeViewReveal: dispatch `window.treeView.reveal`
//!
//! ## Contract
//!
//! - Handles the built-in arm for `window.treeView.reveal` in the original dispatch order;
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
			{
				let Handle = Arg_Str(args, 0, method)?;

				let Element =
					args.get(1).cloned().unwrap_or(serde_json::Value::Null);

				let Some((Kind, ViewID, ..)) = Bridge.Handle_Info(&Handle) else {
					return Err(anyhow::anyhow!(
						"{}: unknown tree view handle {}",
						method,
						Handle
					));
				};

				if Kind != "window.createTreeView" {
					return Err(anyhow::anyhow!(
						"{}: handle {} is a {}, not a tree view",
						method,
						Handle,
						Kind
					));
				}

				let _ = Bridge.Handle_State_Update(&Handle, |State| {
					if let Some(Object) = State.as_object_mut() {
						let _ = Object.insert(
							"revealed".to_string(),
							serde_json::json!(true),
						);

						let _ = Object.insert(
							"selection".to_string(),
							serde_json::json!([Element]),
						);
					}
				});

				Ok(serde_json::json!({
					"handle": Handle,
					"revealed": true,
					"viewId": ViewID,
				}))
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
