//! # Host::Runtime::APIBridge::APIBridgeImpl::Methods::Dispatch::DispatchBuiltin::Window::WithProgress: dispatch `window.withProgress`
//!
//! ## Contract
//!
//! - Handles the built-in arm for `window.withProgress` in the original dispatch order;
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
				let Options =
					args.first().cloned().unwrap_or(serde_json::Value::Null);

				let OptionsForCallback = Options.clone();

				let Reply = API
					.window
					.WithProgressAsync(Options)
					.await
					.map_err(|e| anyhow::anyhow!("{}", e))?;

				let ID = Reply
					.get("id")
					.and_then(serde_json::Value::as_str)
					.unwrap_or("progress")
					.to_string();

				let Callback = args
					.get(1)
					.and_then(serde_json::Value::as_str)
					.map(String::from)
					.or_else(|| {
						OptionsForCallback
							.get("callbackId")
							.and_then(serde_json::Value::as_str)
							.map(String::from)
					});

				if let Some(Callback) = Callback {
					let _ = Bridge
						.Invoke_Guest(
							extension_id,
							&serde_json::json!({
								"args": {
									"options": OptionsForCallback.clone(),
									"progressId": ID.clone(),
								},
								"callback": Callback,
								"id": ID.clone(),
								"kind": "progress",
								"options": OptionsForCallback,
								"progressId": ID.clone(),
							}),
						)
						.await;
				}

				Ok(Bridge.Handle_Result(
					extension_id,
					method,
					&ID,
					Disposable::new(),
					Reply,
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
use crate::API::VSCode::Contract::Disposable::ContractDisposable as Disposable;
