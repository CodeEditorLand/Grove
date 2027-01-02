//! # Host::Runtime::APIBridge::APIBridgeImpl::Methods::Dispatch::DispatchBuiltin::Window::ShowInputBox: dispatch `window.showInputBox`
//!
//! ## Contract
//!
//! - Handles the built-in arm for `window.showInputBox` in the original dispatch order;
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
				let (Prompt, Options) = match args.first() {
					Some(serde_json::Value::Object(Object)) => {
						let mut Options = Object.clone();

						let _ = Options.remove("prompt");

						(
							Object
								.get("prompt")
								.and_then(serde_json::Value::as_str)
								.unwrap_or("")
								.to_string(),
							Some(serde_json::Value::Object(Options)),
						)
					},

					_ => (Arg_Str_Or(args, 0, ""), args.get(1).cloned()),
				};

				Ok(serde_json::json!(
					API.window
						.ShowInputBoxWithOptions(Prompt, Options)
						.await
						.map_err(|e| anyhow::anyhow!("{}", e))?
				))
			}
		}
		.await;

		Outcome
	});

	Future
}

use anyhow::Result;

use crate::Host::Runtime::APIBridge::APIBridgeImpl::APIBridgeAPIBridgeImpl;
use crate::Host::Runtime::APIBridge::Arguments::Scalar::Arg_Str_Or::Fn as Arg_Str_Or;
