//! # Host::Runtime::APIBridge::APIBridgeImpl::Methods::Dispatch::DispatchBuiltin::Window::QuickPickSetItems: dispatch `window.quickPick.setItems`, `window.quickPick.setActiveItems`
//!
//! ## Contract
//!
//! - Handles the built-in arm for `window.quickPick.setItems`, `window.quickPick.setActiveItems` in the original dispatch order;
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

				let Items = Arg_Items(args, 1);

				let Some((Kind, ..)) = Bridge.Handle_Info(&Handle) else {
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

				let Key = if method == "window.quickPick.setItems" {
					"items"
				} else {
					"activeItems"
				};

				let _ = Bridge.Handle_State_Update(&Handle, move |State| {
					if let Some(Object) = State.as_object_mut() {
						let _ = Object
							.insert(Key.to_string(), serde_json::json!(Items));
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
use crate::Host::Runtime::APIBridge::Arguments::Document::Arg_Items::Fn as Arg_Items;
use crate::Host::Runtime::APIBridge::Arguments::Scalar::Arg_Str::Fn as Arg_Str;
