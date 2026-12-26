//! # VSCode::WorkspaceSurface::Workspace::Methods::Events::Document::OnDidCloseTextDocument: Subscribe to text-document closes
//!
//! ## Contract
//!
//! - Subscribe to text-document closes.
//!
//! ## Limits
//!
//! - See the item contract below for details.

impl Struct {

	/// Subscribe to text-document closes.
	pub fn OnDidCloseTextDocument(&self) -> Disposable {
		self.Subscribe("onDidCloseTextDocument")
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
