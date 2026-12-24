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

use crate::API::VSCode::WorkspaceSurface::Workspace::Struct;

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
