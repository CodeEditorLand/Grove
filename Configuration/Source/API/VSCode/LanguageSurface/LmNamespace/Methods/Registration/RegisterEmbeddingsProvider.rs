//! # API::VSCode::LanguageSurface::LmNamespace::Methods::Registration::RegisterEmbeddingsProvider: Register an embeddings provider
//!
//! ## Contract
//!
//! - Register an embeddings provider.
//!
//! ## Limits
//!
//! - See the item contract below for details.

impl Struct {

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
			Disposable::Struct as Disposable,
			ProviderStore::Struct as ProviderStore,
		},
		LanguageSurface::LmNamespace::Struct,
	},
	Transport::Strategy::Transport::Enum as Transport,
	dev_log,
};
