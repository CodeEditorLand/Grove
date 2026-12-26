//! # VSCode::WorkspaceSurface::Workspace::Methods::Events::Subscribe::Subscribe: Register one `workspace.<event>` subscription
//!
//! ## Contract
//!
//! - Register one `workspace.<event>` subscription.
//!
//! ## Limits
//!
//! - See the item contract below for details.

impl Struct {

	/// Register one `workspace.<event>` subscription.
	pub(in crate::API::VSCode::WorkspaceSurface::Workspace) fn Subscribe(
		&self,

		event:&str,
	) -> Disposable {
		let Method = format!("workspace.{}", event);

		Registration::Register::Fn(
			&self.store,

			&self.transport,

			"workspaceEvent",

			event,

			"",

			&Method,

			"workspace.unregisterEvent",

			"Workspace",

			"subscribed to workspace event",

			"unsubscribed from workspace event",
		)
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
