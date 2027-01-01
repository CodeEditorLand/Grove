//! # API::VSCode::LanguageSurface::LmNamespace::Methods::Registration::RegisterToolDefinition: Register a language-model tool definition
//!
//! ## Contract
//!
//! - Register a language-model tool definition.
//!
//! ## Limits
//!
//! - See the item contract below for details.

impl LanguageSurfaceLmNamespace {

	/// Register a language-model tool definition.
	pub fn RegisterToolDefinition(&self, Name:&str) -> Disposable {
		crate::API::VSCode::Contract::Registration::Register::Fn(
			&self.store,

			&self.transport,

			"lmToolDefinition",

			Name,

			"",

			"lm.registerToolDefinition",

			"lm.unregisterToolDefinition",

			"LmNamespace",

			"registered tool definition",

			"unregistered tool definition",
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
