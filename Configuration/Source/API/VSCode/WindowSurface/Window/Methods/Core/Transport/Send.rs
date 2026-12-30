//! # VSCode::WindowSurface::Window::Methods::Core::Transport::Send: Spawn one fire-and-forget notification
//!
//! ## Contract
//!
//! - Spawn one fire-and-forget notification.
//!
//! ## Limits
//!
//! - See the item contract below for details.

impl Struct {
	/// Spawn one fire-and-forget notification.
	pub(in crate::API::VSCode::WindowSurface::Window) fn Send(
		transport:&Arc<Transport>,

		method:&str,

		parameters:serde_json::Value,
	) {
		let msg =
			serde_json::json!({ "method": method, "parameters": parameters });

		if let Ok(bytes) = serde_json::to_vec(&msg) {
			let t = Arc::clone(transport);

			let _ = Hosted::Execution::Spawn::Owned(
				Hosted::Execution::Lane::Enum::Background,
				async move {
					let _ = t.SendNoResponse(&bytes).await;
				},
			);
		}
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
