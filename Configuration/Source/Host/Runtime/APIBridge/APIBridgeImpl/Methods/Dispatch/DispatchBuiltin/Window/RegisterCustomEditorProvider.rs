//! # Host::Runtime::APIBridge::APIBridgeImpl::Methods::Dispatch::DispatchBuiltin::Window::RegisterCustomEditorProvider: dispatch `window.registerCustomEditorProvider`
//!
//! ## Contract
//!
//! - Handles the built-in arm for `window.registerCustomEditorProvider` in the original dispatch order;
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
				let ViewType = Arg_Str(args, 0, method)?;

				let Options = args
					.get(2)
					.or_else(|| args.get(1))
					.cloned()
					.unwrap_or(serde_json::Value::Null);

				let Disposable =
					API.window.RegisterCustomEditorProviderWithOptions(
						&ViewType,
						Options.clone(),
					);

				Ok(Bridge.Handle_Result(
					extension_id,
					method,
					&ViewType,
					Disposable,
					serde_json::json!({
						"options": Options,
						"viewType": ViewType.clone(),
					}),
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
use crate::Host::Runtime::APIBridge::Arguments::Scalar::Arg_Str::Fn as Arg_Str;
use crate::API::VSCode::Contract::Disposable::ContractDisposable as Disposable;
