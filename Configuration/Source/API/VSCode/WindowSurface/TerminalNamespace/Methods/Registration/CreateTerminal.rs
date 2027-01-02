//! # API::VSCode::WindowSurface::TerminalNamespace::Methods::Registration::CreateTerminal: create a terminal with `Name` and `Shell`; returns a `Disposable` that removes the registration and forwards disposal
//!
//! ## Contract
//!
//! - create a terminal with `Name` and `Shell`; returns a `Disposable` that
//!   removes the registration and forwards disposal.
//!
//! ## Limits
//!
//! - See the item contract below for details.

impl WindowSurfaceTerminalNamespace {
	/// Create a terminal with `Name` and `Shell`; returns a `Disposable` that
	/// removes the registration and forwards disposal.
	pub fn CreateTerminal(&self, Name: &str, Shell: &str) -> Disposable {
		let Handle = self.store.insert_with_trigger("terminal", Name, Shell);

		let TerminalID = format!("terminal-{}", Hosted::Identity::UUID::Mint());

		let Terminal = serde_json::json!({
			"handle": Handle,
			"id": TerminalID.clone(),
			"name": Name,
			"shell": Shell,
		});

		if let Ok(mut Terminals) = self.terminals.write() {
			Terminals.push(Terminal);
		}

		dev_log!(
			"extensions",
			"[TerminalNamespace] created terminal handle={} name={}",
			Handle,
			Name
		);

		if let Some(Transport) = &self.transport {
			let Notification = serde_json::json!({
				"method": "terminal.createTerminal",
				"parameters": {
					"extension_id": "grove-extension",
					"handle": Handle,
					"name": Name,
					"shell": Shell,
				}
			});

			if let Ok(Bytes) = serde_json::to_vec(&Notification) {
				let TransportClone = Arc::clone(Transport);

				let _ = Hosted::Execution::Spawn::Owned(
					Hosted::Execution::Lane::ExecutionLane::Background,
					async move {
						let _ = TransportClone.SendNoResponse(&Bytes).await;
					},
				);
			}
		}

		let Store = Arc::clone(&self.store);

		let TerminalsForDispose = Arc::clone(&self.terminals);

		let TerminalIDForDispose = TerminalID.clone();

		let TransportForDispose = self.transport.as_ref().map(Arc::clone);

		Disposable::WithCallback(Box::new(move || {
			Store.remove(Handle);

			if let Ok(mut Terminals) = TerminalsForDispose.write() {
				Terminals.retain(|Terminal| {
					Terminal
						.get("id")
						.and_then(serde_json::Value::as_str)
						.map(|ID| ID != TerminalIDForDispose.as_str())
						.unwrap_or(true)
				});
			}

			dev_log!(
				"extensions",
				"[TerminalNamespace] disposed terminal handle={}",
				Handle
			);

			if let Some(Transport) = &TransportForDispose {
				let Notification = serde_json::json!({
					"method": "terminal.disposeTerminal",
					"parameters": {
						"extension_id": "grove-extension",
						"handle": Handle,
					}
				});

				if let Ok(Bytes) = serde_json::to_vec(&Notification) {
					let TransportClone = Arc::clone(Transport);

					let _ = Hosted::Execution::Spawn::Owned(
						Hosted::Execution::Lane::ExecutionLane::Background,
						async move {
							let _ = TransportClone.SendNoResponse(&Bytes).await;
						},
					);
				}
			}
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
		},
		WindowSurface::TerminalNamespace::WindowSurfaceTerminalNamespace,
	},
	Transport::Strategy::Transport::StrategyTransport as Transport,
	dev_log,
};
