//! # VSCode::WindowSurface::Window::Methods::Messages::Progress::ReportProgress: Report progress for a progress id (`progress:report`)
//!
//! ## Contract
//!
//! - Report progress for a progress id (`progress:report`).
//!
//! ## Limits
//!
//! - See the item contract below for details.

impl WindowSurfaceWindow {

	/// Report progress for a progress id (`progress:report`).
	pub fn ReportProgress(
		&self,

		id:&str,

		increment:Option<f64>,

		message:Option<String>,
	) -> Result<(), String> {
		self.Notify(
			"progress:report",

			serde_json::json!([
				id,

				increment.unwrap_or(0.0),

				message.unwrap_or_default(),
			]),
		);

		Ok(())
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
