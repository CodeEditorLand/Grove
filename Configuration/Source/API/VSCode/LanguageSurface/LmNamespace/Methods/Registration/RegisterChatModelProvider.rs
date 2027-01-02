//! # API::VSCode::LanguageSurface::LmNamespace::Methods::Registration::RegisterChatModelProvider: register a language-model chat provider with `ID` and `Label`; returns a `Disposable` that removes the registration and forwards disposal
//!
//! ## Contract
//!
//! - register a language-model chat provider with `ID` and `Label`; returns a
//!   `Disposable` that removes the registration and forwards disposal.
//!
//! ## Limits
//!
//! - See the item contract below for details.

impl LanguageSurfaceLmNamespace {
	/// Register a language-model chat provider with `ID` and `Label`; returns
	/// a `Disposable` that removes the registration and forwards disposal.
	pub fn RegisterChatModelProvider(
		&self,

		ID: &str,

		Label: &str,
	) -> Disposable {
		crate::API::VSCode::Contract::Registration::Register::Fn(
			&self.store,
			&self.transport,
			"lm",
			ID,
			Label,
			"lm.registerLanguageModelChatProvider",
			"lm.unregisterLanguageModelChatProvider",
			"LmNamespace",
			"registered chat model provider",
			"unregistered chat model provider",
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
