//! # VSCode::WorkspaceSurface::Workspace::Methods::State::Folders::WorkspaceFoldersAsync: Get workspace folders by querying Mountain via the transport
//!
//! ## Contract
//!
//! - Get workspace folders by querying Mountain via the transport.
//!
//! ## Limits
//!
//! - See the item contract below for details.

impl Struct {
	/// Get workspace folders by querying Mountain via the transport.
	///
	/// Falls back to an empty vec on any transport or parse error.
	pub async fn WorkspaceFoldersAsync(&self) -> Vec<WorkspaceFolder> {
		let t = G!(Let_Some(&self.transport, t, {
			return Vec::new();
		}));

		let msg = serde_json::json!({"method":"workspaces:getFolders","parameters":{}});

		let Ok(bytes) = serde_json::to_vec(&msg) else {
			return Vec::new();
		};

		match t.send(&bytes).await {
			Ok(response) => {
				match serde_json::from_slice::<Vec<WorkspaceFolder>>(&response)
				{
					Ok(Folders) => {
						self.Prime(Folders.clone());

						Folders
					},

					Err(e) => {
						dev_log!(
							"workspace",
							"[WorkspaceFoldersAsync] parse error: {}",
							e
						);

						Vec::new()
					},
				}
			},

			Err(e) => {
				dev_log!("workspace", "[WorkspaceFoldersAsync] error: {}", e);

				Vec::new()
			},
		}
	}
}

use crate::API::VSCode::WorkspaceSurface::Workspace::Struct;

use crate::API::VSCode::WorkspaceSurface::Workspace::WorkspaceFolder::Struct as WorkspaceFolder;

use std::sync::{Arc, RwLock};

use base64::Engine;
use serde::{Deserialize, Serialize};
use serde_json;

use crate::{Transport::Strategy::Transport::Enum as Transport, dev_log};
use crate::API::VSCode::{
	Contract::{Disposable::Struct as Disposable, ProviderStore::Struct as ProviderStore, Registration},
	WorkspaceSurface::{
		WorkspaceConfiguration::Struct as WorkspaceConfiguration,
		WorkspaceFs::Struct as WorkspaceFs,
	},
};
