//! # API::VSCode::LanguageSurface::LmNamespace::Methods::Events::OnDidChangeChatRequestTools: Subscribe to chat request tool changes
//!
//! ## Contract
//!
//! - Subscribe to chat request tool changes.
//!
//! ## Limits
//!
//! - See the item contract below for details.

impl LanguageSurfaceLmNamespace {

	/// Subscribe to chat request tool changes.
	pub fn OnDidChangeChatRequestTools(&self) -> Disposable {
		crate::API::VSCode::Contract::Registration::Register::Fn(
			&self.store,

			&self.transport,

			"lmEvent",

			"onDidChangeChatRequestTools",

			"",

			"lm.onDidChangeChatRequestTools",

			"lm.unregisterOnDidChangeChatRequestTools",

			"LmNamespace",

			"subscribed to chat request tool changes",

			"unsubscribed from chat request tool changes",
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
		LanguageSurface::LmNamespace::LanguageSurfaceLmNamespace,
	},
	Transport::Strategy::Transport::StrategyTransport as Transport,
	dev_log,
};
