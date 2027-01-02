//! # Host::Runtime::APIBridge::APIBridgeImpl::Methods::Dispatch::DispatchBuiltin::Window::ShowWorkspaceFolderPick: dispatch `window.showWorkspaceFolderPick`
//!
//! ## Contract
//!
//! - Handles the built-in arm for `window.showWorkspaceFolderPick` in the original dispatch order;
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

				let Folder = API
					.window
					.ShowWorkspaceFolderPick(Options)
					.await
					.map_err(|e| anyhow::anyhow!("{}", e))?;

				if Folder.is_some() {
					Ok(serde_json::json!(Folder))
				} else {
					Ok(serde_json::json!(
						API.workspace.WorkspaceFolders().into_iter().next()
					))
				}
			}
		}
		.await;

		Outcome
	});

	Future
}

use anyhow::Result;

use crate::Host::Runtime::APIBridge::APIBridgeImpl::APIBridgeAPIBridgeImpl;
