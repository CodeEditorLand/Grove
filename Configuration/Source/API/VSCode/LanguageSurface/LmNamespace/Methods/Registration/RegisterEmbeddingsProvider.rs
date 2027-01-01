//! # API::VSCode::LanguageSurface::LmNamespace::Methods::Registration::RegisterEmbeddingsProvider: Register an embeddings provider
//!
//! ## Contract
//!
//! - Register an embeddings provider.
//!
//! ## Limits
//!
//! - See the item contract below for details.

impl LanguageSurfaceLmNamespace {

	/// Register an embeddings provider.
	pub fn RegisterEmbeddingsProvider(&self, ID:&str) -> Disposable {
		crate::API::VSCode::Contract::Registration::Register::Fn(
			&self.store,

			&self.transport,

			"lmEmbeddingsProvider",

			ID,

			"",

			"lm.registerEmbeddingsProvider",

			"lm.unregisterEmbeddingsProvider",

			"LmNamespace",

			"registered embeddings provider",

			"unregistered embeddings provider",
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
