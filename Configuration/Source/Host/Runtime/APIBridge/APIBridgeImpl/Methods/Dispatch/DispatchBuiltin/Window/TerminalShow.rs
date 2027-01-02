//! # Host::Runtime::APIBridge::APIBridgeImpl::Methods::Dispatch::DispatchBuiltin::Window::TerminalShow: dispatch `window.terminal.show`, `window.terminal.hide`
//!
//! ## Contract
//!
//! - Handles the built-in arm for `window.terminal.show`, `window.terminal.hide` in the original dispatch order;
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
						"{}: unknown terminal handle {}",
						method,
						Handle
					));
				};

				if Kind != "window.createTerminal" {
					return Err(anyhow::anyhow!(
						"{}: handle {} is a {}, not a terminal",
						method,
						Handle,
						Kind
					));
				}

				let TerminalID = Data
					.get("terminalHandle")
					.and_then(serde_json::Value::as_u64)
					.unwrap_or(0) as u32;

				let Visible = method == "window.terminal.show";

				if Visible {
					let PreserveFocus = args
						.get(1)
						.and_then(serde_json::Value::as_bool)
						.unwrap_or(false);

					API.terminal
						.Show(TerminalID, PreserveFocus)
						.await
						.map_err(|e| anyhow::anyhow!("{}", e))?;
				} else {
					API.terminal
						.Hide(TerminalID)
						.await
						.map_err(|e| anyhow::anyhow!("{}", e))?;
				}

				let _ = Bridge.Handle_State_Update(&Handle, move |State| {
					if let Some(Object) = State.as_object_mut() {
						let _ = Object.insert(
							"visible".to_string(),
							serde_json::json!(Visible),
						);
					}
				});

				Ok(serde_json::json!({
					"handle": Handle,
					"visible": Visible,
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
