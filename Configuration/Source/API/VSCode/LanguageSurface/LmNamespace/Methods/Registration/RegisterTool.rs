//! # API::VSCode::LanguageSurface::LmNamespace::Methods::Registration::RegisterTool: Register a language-model tool
//!
//! ## Contract
//!
//! - Register a language-model tool.
//!
//! ## Limits
//!
//! - See the item contract below for details.

impl LanguageSurfaceLmNamespace {

	/// Register a language-model tool.
	pub fn RegisterTool(&self, Name:&str) -> Disposable {
		crate::API::VSCode::Contract::Registration::Register::Fn(
			&self.store,

			&self.transport,

			"lmTool",

			Name,

			"",

			"lm.registerTool",

			"lm.unregisterTool",

			"LmNamespace",

			"registered language model tool",

			"unregistered language model tool",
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
