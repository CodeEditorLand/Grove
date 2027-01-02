//! # Host::Runtime::APIBridge::APIBridgeImpl::Methods::Dispatch::DispatchBuiltin::Workspace::UpdateWorkspaceFolders: dispatch `workspace.updateWorkspaceFolders`
//!
//! ## Contract
//!
//! - Handles the built-in arm for `workspace.updateWorkspaceFolders` in the original dispatch order;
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
				Ok(serde_json::json!(
					API.workspace
						.UpdateWorkspaceFolders(
							args.first()
								.and_then(serde_json::Value::as_u64)
								.map(|Value| Value as u32),
							args.get(1)
								.and_then(serde_json::Value::as_u64)
								.map(|Value| Value as u32),
							args.get(2)
								.and_then(serde_json::Value::as_array)
								.map(|Items| {
									Items
										.iter()
										.filter_map(|Item| {
											serde_json::from_value::<
												WorkspaceFolder,
											>(
												Item.clone()
											)
											.ok()
										})
										.collect::<Vec<WorkspaceFolder>>()
								})
						)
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
use crate::API::VSCode::WorkspaceSurface::Workspace::WorkspaceFolder::WorkspaceWorkspaceFolder as WorkspaceFolder;
