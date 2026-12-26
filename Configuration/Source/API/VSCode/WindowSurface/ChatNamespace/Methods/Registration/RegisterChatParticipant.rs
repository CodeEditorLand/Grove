//! # API::VSCode::WindowSurface::ChatNamespace::Methods::Registration::RegisterChatParticipant: Register a chat participant with `ID` and `Label`; returns a
//!
//! ## Contract
//!
//! - Register a chat participant with `ID` and `Label`; returns a.
//!
//! ## Limits
//!
//! - See the item contract below for details.

impl Struct {

	/// Register a chat participant with `ID` and `Label`; returns a
	/// `Disposable` that removes the registration and forwards disposal.
	pub fn RegisterChatParticipant(&self, ID:&str, Label:&str) -> Disposable {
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
			Disposable::Struct as Disposable,
			ProviderStore::Struct as ProviderStore,
		},
		WindowSurface::ChatNamespace::Struct,
	},
	Transport::Strategy::Transport::Enum as Transport,
	dev_log,
};
