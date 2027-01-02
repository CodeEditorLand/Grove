//! # Host::Runtime::APIBridge::APIBridgeImpl::Methods::Dispatch::DispatchBuiltin::Window::ProgressEnd: dispatch `window.progress.end`
//!
//! ## Contract
//!
//! - Handles the built-in arm for `window.progress.end` in the original dispatch order;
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
				let ID = Arg_Str(args, 0, method)?;

				let Target = Bridge.Resolve_Handle_ID(&ID);

				API.window
					.EndProgress(&Target)
					.map_err(|e| anyhow::anyhow!("{}", e))?;

				let Handle = if Bridge.handles.contains_key(&ID) {
					ID.clone()
				} else {
					Bridge.Find_Handle("window.withProgress", &ID)
						.unwrap_or_else(|| ID.clone())
				};

				Ok(serde_json::json!({
					"disposed": Bridge.DisposeHandle(&Handle),
					"id": Target,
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
