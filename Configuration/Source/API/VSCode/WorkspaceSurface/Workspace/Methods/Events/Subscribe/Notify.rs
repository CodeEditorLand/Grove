//! # VSCode::WorkspaceSurface::Workspace::Methods::Events::Subscribe::Notify: Forward one fire-and-forget `workspace:*` notification
//!
//! ## Contract
//!
//! - Forward one fire-and-forget `workspace:*` notification.
//!
//! ## Limits
//!
//! - See the item contract below for details.

impl Struct {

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

		let bytes = serde_json::to_vec(&msg)
			.map_err(|e| format!("{} serialise: {}", method, e))?;

		let t = Arc::clone(t);

		if let Ok(Runtime) = tokio::runtime::Handle::try_current() {
			Runtime.spawn(async move {
				let _ = t.SendNoResponse(&bytes).await;
			});
		}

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
			Disposable::Struct as Disposable,
			ProviderStore::Struct as ProviderStore,
			Registration,
		},
		WorkspaceSurface::{
			Workspace::Struct,
			WorkspaceConfiguration::Struct as WorkspaceConfiguration,
			WorkspaceFS::Struct as WorkspaceFS,
		},
	},
	Transport::Strategy::Transport::Enum as Transport,
	dev_log,
};
