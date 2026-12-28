//! # API::VSCode::WorkspaceSurface::NotebooksNamespace::Methods::Registration::CreateRendererMessaging: Create renderer messaging for `ID`
//!
//! ## Contract
//!
//! - Create renderer messaging for `ID`.
//!
//! ## Limits
//!
//! - See the item contract below for details.

impl Struct {

	/// Create renderer messaging for `ID`.
	pub fn CreateRendererMessaging(&self, ID:&str) -> Disposable {
		crate::API::VSCode::Contract::Registration::Register::Fn(
			&self.store,

			&self.transport,

			"notebookRendererMessaging",

			ID,

			"",

			"notebooks.createRendererMessaging",

			"notebooks.disposeRendererMessaging",

			"NotebooksNamespace",

			"created notebook renderer messaging",

			"disposed notebook renderer messaging",
		)
	}
}

use std::sync::Arc;

use serde_json;

use crate::{
	API::VSCode::{
		Contract::{
			Disposable::Struct as Disposable,
			ProviderStore::Struct as ProviderStore,
		},
		WorkspaceSurface::NotebooksNamespace::Struct,
	},
	Transport::Strategy::Transport::Enum as Transport,
	dev_log,
};
