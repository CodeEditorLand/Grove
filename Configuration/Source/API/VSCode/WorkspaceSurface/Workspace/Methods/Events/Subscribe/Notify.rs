//! # VSCode::WorkspaceSurface::Workspace::Methods::Events::Subscribe::Notify: Forward one fire-and-forget `workspace:*` notification
//!
//! ## Contract
//!
//! - Forward one fire-and-forget `workspace:*` notification.
//!
//! ## Limits
//!
//! - See the item contract below for details.

impl WorkspaceSurfaceWorkspace {

	/// Forward one fire-and-forget `workspace:*` notification.
	pub(in crate::API::VSCode::WorkspaceSurface::Workspace) fn Notify(
		&self,

		method:&str,

		parameters:serde_json::Value,
	) -> Result<(), String> {
		let Some(t) = &self.transport else {
			return Err(format!("{} requires a transport", method));
		};

		let msg =
			serde_json::json!({ "method": method, "parameters": parameters });

		let bytes = G!((serde_json::to_vec(&msg)) |> Spanned("{} serialise: {}", method))?;

		let t = Arc::clone(t);

		let _ = Hosted::Execution::Spawn::Owned(
			Hosted::Execution::Lane::ExecutionLane::Background,

			async move {
				let _ = t.SendNoResponse(&bytes).await;
			},
		);

		Ok(())
	}
}

use std::sync::{Arc, RwLock};

use base64::Engine;

use serde::{Deserialize, Serialize};

use serde_json;

use crate::{
	API::VSCode::{
		Contract::{
			Disposable::ContractDisposable as Disposable,
			ProviderStore::ContractProviderStore as ProviderStore,
			Registration,
		},
		WorkspaceSurface::{
			Workspace::WorkspaceSurfaceWorkspace,
			WorkspaceConfiguration::WorkspaceSurfaceWorkspaceConfiguration as WorkspaceConfiguration,
			WorkspaceFS::WorkspaceSurfaceWorkspaceFS as WorkspaceFS,
		},
	},
	Transport::Strategy::Transport::StrategyTransport as Transport,
	dev_log,
};
