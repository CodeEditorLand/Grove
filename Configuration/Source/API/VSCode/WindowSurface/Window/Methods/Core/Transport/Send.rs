//! # VSCode::WindowSurface::Window::Methods::Core::Transport::Send: Spawn one fire-and-forget notification
//!
//! ## Contract
//!
//! - Spawn one fire-and-forget notification.
//!
//! ## Limits
//!
//! - See the item contract below for details.

impl WindowSurfaceWindow {
	/// Spawn one fire-and-forget notification.
	pub(in crate::API::VSCode::WindowSurface::Window) fn Send(
		transport: &Arc<Transport>,

		method: &str,

		parameters: serde_json::Value,
	) {
		let msg =
			serde_json::json!({ "method": method, "parameters": parameters });

		if let Ok(bytes) = serde_json::to_vec(&msg) {
			let t = Arc::clone(transport);

			let _ = Hosted::Execution::Spawn::Owned(
				Hosted::Execution::Lane::ExecutionLane::Background,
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
			Disposable::ContractDisposable as Disposable,
			ProviderStore::ContractProviderStore as ProviderStore,
			Registration,
		},
		WindowSurface::{
			OutputChannel::WindowSurfaceOutputChannel as OutputChannel,
			TerminalNamespace::WindowSurfaceTerminalNamespace as TerminalNamespace,
			WebviewNamespace::WindowSurfaceWebviewNamespace as WebviewNamespace,
			Window::WindowSurfaceWindow,
		},
	},
	Transport::Strategy::Transport::StrategyTransport as Transport,
};
