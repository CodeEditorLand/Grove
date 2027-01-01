//! # VSCode::WorkspaceSurface::Workspace::Methods::State::Folders::UpdateWorkspaceFolders: Update the workspace folders list
//!
//! ## Contract
//!
//! - Update the workspace folders list.
//!
//! ## Limits
//!
//! - See the item contract below for details.

impl WorkspaceSurfaceWorkspace {
	/// Update the workspace folders list.
	pub async fn UpdateWorkspaceFolders(
		&self,

		start: Option<u32>,

		delete_count: Option<u32>,

		added: Option<Vec<WorkspaceFolder>>,
	) -> Result<bool, String> {
		let reply = self
			.Request(
				"workspace:updateWorkspaceFolders",
				serde_json::json!({
					"added": added.clone(),
					"deleteCount": delete_count,
					"start": start,
				}),
			)
			.await;

		match reply {
			Ok(Some(Value)) => Ok(Value.as_bool().unwrap_or(false)),

			_ => {
				let mut Folders = self.WorkspaceFolders();

				let Start = start.unwrap_or(0) as usize;

				let DeleteCount = delete_count.unwrap_or(0) as usize;

				if Start <= Folders.len() {
					let End = (Start + DeleteCount).min(Folders.len());

					let _ = Folders.drain(Start..End);
				}

				if let Some(Added) = added {
					Folders.extend(Added);
				}

				for (Index, Folder) in Folders.iter_mut().enumerate() {
					Folder.index = Index as u32;
				}

				self.Prime(Folders);

				Ok(true)
			},
		}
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
			Workspace::{
				WorkspaceFolder::WorkspaceWorkspaceFolder as WorkspaceFolder,
				WorkspaceSurfaceWorkspace,
			},
			WorkspaceConfiguration::WorkspaceSurfaceWorkspaceConfiguration as WorkspaceConfiguration,
			WorkspaceFS::WorkspaceSurfaceWorkspaceFS as WorkspaceFS,
		},
	},
	Transport::Strategy::Transport::StrategyTransport as Transport,
	dev_log,
};
