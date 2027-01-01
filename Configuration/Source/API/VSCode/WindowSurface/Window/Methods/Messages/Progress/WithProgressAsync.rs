//! # VSCode::WindowSurface::Window::Methods::Messages::Progress::WithProgressAsync: Begin a host progress report and return `{ id }`
//!
//! ## Contract
//!
//! - Begin a host progress report and return `{ id }`.
//!
//! ## Limits
//!
//! - See the item contract below for details.

impl WindowSurfaceWindow {

	/// Begin a host progress report and return `{ id }`.
	///
	/// Sends `progress:begin` with the positional
	/// `[location, title, cancellable]` shape Mountain's handler reads and
	/// returns the minted progress id. The id is what
	/// `ReportProgress`/`EndProgress` address.
	pub async fn WithProgressAsync(
		&self,

		options:serde_json::Value,
	) -> Result<serde_json::Value, String> {
		let Object = options.as_object();

		let Location = Object
			.and_then(|Object| Object.get("location"))
			.and_then(serde_json::Value::as_str)
			.unwrap_or("notification");

		let Title = Object
			.and_then(|Object| Object.get("title"))
			.and_then(serde_json::Value::as_str)
			.unwrap_or("");

		let Cancellable = Object
			.and_then(|Object| Object.get("cancellable"))
			.and_then(serde_json::Value::as_bool)
			.unwrap_or(false);

		let ID = match self
			.Request(
				"progress:begin",

				serde_json::json!([Location, Title, Cancellable]),
			)
			.await?
		{
			Some(serde_json::Value::String(ID)) => ID,

			Some(serde_json::Value::Object(Object)) => {
				Object
					.get("id")
					.and_then(serde_json::Value::as_str)
					.map(String::from)
					.unwrap_or_else(|| {
						format!("progress-{}", Hosted::Identity::UUID::Mint())
					})
			},

			_ => format!("progress-{}", Hosted::Identity::UUID::Mint()),
		};

		Ok(serde_json::json!({
			"cancellable": Cancellable,
			"id": ID,
			"location": Location,
			"title": Title,
		}))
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
