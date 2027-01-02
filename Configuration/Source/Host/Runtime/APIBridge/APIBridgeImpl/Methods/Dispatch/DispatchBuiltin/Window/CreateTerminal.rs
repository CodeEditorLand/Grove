//! # Host::Runtime::APIBridge::APIBridgeImpl::Methods::Dispatch::DispatchBuiltin::Window::CreateTerminal: dispatch `window.createTerminal`
//!
//! ## Contract
//!
//! - Handles the built-in arm for `window.createTerminal` in the original dispatch order;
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
				let (Name, Shell) = match args.first() {
					Some(serde_json::Value::Object(Object)) => {
						(
							Object
								.get("name")
								.and_then(serde_json::Value::as_str)
								.unwrap_or("terminal")
								.to_string(),
							Object
								.get("shellPath")
								.and_then(serde_json::Value::as_str)
								.unwrap_or("")
								.to_string(),
						)
					},

					_ => {
						(
							Arg_Str_Or(args, 0, "terminal"),
							Arg_Str_Or(args, 1, ""),
						)
					},
				};

				let Disposable = API.terminal.CreateTerminal(&Name, &Shell);

				let Extra = serde_json::json!({
					"name": Name.clone(),
					"shell": Shell,
					"terminalHandle": API
					.terminal
					.LocalTerminals()
					.into_iter()
					.last()
					.unwrap_or_else(|| serde_json::json!({}))
						.get("handle")
						.cloned()
						.unwrap_or(serde_json::Value::Null),
				});

				Ok(Bridge.Handle_Result(
					extension_id,
					method,
					&Name,
					Disposable,
					Extra,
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
use crate::API::VSCode::Contract::Disposable::ContractDisposable as Disposable;
