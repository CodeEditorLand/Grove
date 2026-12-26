//! # VSCode::WindowSurface::Window::Methods::Surfaces::CreateTreeViewWithOptions: Create a tree view for `view_id` and serialize its options as the registration label so the host can apply `showCollapseAll`, `canSelectMany`, `dragAndDropController` flags and the like
//!
//! ## Contract
//!
//! - Create a tree view for `view_id` and serialize its options as the
//!   registration label so the host can apply `showCollapseAll`,
//!   `canSelectMany`, `dragAndDropController` flags and the like.
//!
//! ## Limits
//!
//! - See the item contract below for details.

impl Struct {

	/// Create a tree view for `view_id` and serialize its options as the
	/// registration label so the host can apply `showCollapseAll`,
	/// `canSelectMany`, `dragAndDropController` flags and the like.
	pub fn CreateTreeViewWithOptions(
		&self,

		view_id:&str,

		options:serde_json::Value,
	) -> Disposable {
		let Label =
			if options.is_null() { String::new() } else { options.to_string() };

		Registration::Register::Fn(
			&self.store,

			&self.transport,

			"treeView",

			view_id,

			&Label,

			"window.createTreeView",

			"window.disposeTreeView",

			"Window",

			"created tree view",

			"disposed tree view",
		)
	}
}

use std::sync::{Arc, RwLock};

use serde_json;

use crate::{
	API::VSCode::{
		Contract::{
			Disposable::Struct as Disposable,
			ProviderStore::Struct as ProviderStore,
			Registration,
		},
		WindowSurface::{
			OutputChannel::Struct as OutputChannel,
			TerminalNamespace::Struct as TerminalNamespace,
			WebviewNamespace::Struct as WebviewNamespace,
			Window::Struct,
		},
	},
	Transport::Strategy::Transport::Enum as Transport,
};
