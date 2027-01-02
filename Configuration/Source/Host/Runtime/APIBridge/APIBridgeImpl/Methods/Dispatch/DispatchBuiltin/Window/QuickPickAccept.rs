//! # Host::Runtime::APIBridge::APIBridgeImpl::Methods::Dispatch::DispatchBuiltin::Window::QuickPickAccept: dispatch `window.quickPick.accept`
//!
//! ## Contract
//!
//! - Handles the built-in arm for `window.quickPick.accept` in the original dispatch order;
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

				let State = Bridge
					.Handle_State_Get(&Handle)
					.unwrap_or_else(|| serde_json::json!({}));

				let Accepted = State
					.get("selectedItems")
					.or_else(|| State.get("activeItems"))
					.cloned()
					.unwrap_or(serde_json::Value::Null);

				let _ = Bridge.Handle_State_Update(&Handle, |State| {
					if let Some(Object) = State.as_object_mut() {
						let _ = Object.insert(
							"visible".to_string(),
							serde_json::json!(false),
						);
					}
				});

				Ok(serde_json::json!({
					"accepted": Accepted,
					"handle": Handle,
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
