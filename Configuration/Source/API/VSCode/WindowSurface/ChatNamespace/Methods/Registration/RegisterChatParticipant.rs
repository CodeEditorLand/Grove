//! # API::VSCode::WindowSurface::ChatNamespace::Methods::Registration::RegisterChatParticipant: register a chat participant with `ID` and `Label`; returns a `Disposable` that removes the registration and forwards disposal
//!
//! ## Contract
//!
//! - register a chat participant with `ID` and `Label`; returns a
//!   `Disposable` that removes the registration and forwards disposal.
//!
//! ## Limits
//!
//! - See the item contract below for details.

impl WindowSurfaceChatNamespace {
	/// Register a chat participant with `ID` and `Label`; returns a
	/// `Disposable` that removes the registration and forwards disposal.
	pub fn RegisterChatParticipant(&self, ID: &str, Label: &str) -> Disposable {
		crate::API::VSCode::Contract::Registration::Register::Fn(
			&self.store,
			&self.transport,
			"chat",
			ID,
			Label,
			"chat.registerChatParticipant",
			"chat.unregisterChatParticipant",
			"ChatNamespace",
			"registered chat participant",
			"unregistered chat participant",
		)
	}
}

use std::sync::Arc;

use serde_json;

use crate::{
	API::VSCode::{
		Contract::{
			Disposable::ContractDisposable as Disposable,
			ProviderStore::ContractProviderStore as ProviderStore,
		},
		WindowSurface::ChatNamespace::WindowSurfaceChatNamespace,
	},
	Transport::Strategy::Transport::StrategyTransport as Transport,
	dev_log,
};
