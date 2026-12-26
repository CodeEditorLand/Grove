//! # API::VSCode::LanguageSurface::LmNamespace::Methods::Events::OnDidChangeChatModels: Subscribe to chat-model changes
//!
//! ## Contract
//!
//! - Subscribe to chat-model changes.
//!
//! ## Limits
//!
//! - See the item contract below for details.

impl Struct {

	/// Subscribe to chat-model changes.
	pub fn OnDidChangeChatModels(&self) -> Disposable {
		crate::API::VSCode::Contract::Registration::Register::Fn(
			&self.store,

			&self.transport,

			"lmEvent",

			"onDidChangeChatModels",

			"",

			"lm.onDidChangeChatModels",

			"lm.unregisterOnDidChangeChatModels",

			"LmNamespace",

			"subscribed to chat model changes",

			"unsubscribed from chat model changes",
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
		LanguageSurface::LmNamespace::Struct,
	},
	Transport::Strategy::Transport::Enum as Transport,
	dev_log,
};
