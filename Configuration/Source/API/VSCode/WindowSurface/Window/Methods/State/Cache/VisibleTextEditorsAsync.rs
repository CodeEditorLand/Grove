//! # VSCode::WindowSurface::Window::Methods::State::Cache::VisibleTextEditorsAsync: Fetch the visible editors from Mountain and cache them
//!
//! ## Contract
//!
//! - Fetch the visible editors from Mountain and cache them.
//!
//! ## Limits
//!
//! - See the item contract below for details.

impl WindowSurfaceWindow {

	/// Fetch the visible editors from Mountain and cache them.
	pub async fn VisibleTextEditorsAsync(
		&self,
	) -> Result<Vec<serde_json::Value>, String> {
		let reply = match self
			.Request("window:visibleTextEditors", serde_json::json!({}))
			.await
		{
			Ok(reply) => reply,

			Err(_) => return Ok(self.VisibleTextEditors()),
		};

		let Editors = match reply {
			Some(serde_json::Value::Array(Items)) => Items,

			Some(serde_json::Value::Null) | None => {
				return Ok(self.VisibleTextEditors());
			},

			Some(Other) => {
				return Err(format!(
					"window:visibleTextEditors: unexpected reply shape {}",

					Other
				));
			},
		};

		self.PrimeVisibleTextEditors(Editors.clone());

		Ok(Editors)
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
