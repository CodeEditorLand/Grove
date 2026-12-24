//! # API::VSCode::LanguageSurface::LmNamespace::Methods::Events::OnDidChangeEmbeddingModels: Subscribe to embedding model changes
//!
//! ## Contract
//!
//! - Subscribe to embedding model changes.
//!
//! ## Limits
//!
//! - See the item contract below for details.

use crate::API::VSCode::LanguageSurface::LmNamespace::Struct;

use std::sync::Arc;

use serde_json;

use crate::API::VSCode::Contract::{Disposable::Struct as Disposable, ProviderStore::Struct as ProviderStore};
use crate::{Transport::Strategy::Transport::Enum as Transport, dev_log};

impl Struct {
	/// Subscribe to embedding model changes.
	pub fn OnDidChangeEmbeddingModels(&self) -> Disposable {
		crate::API::VSCode::Contract::Registration::Register::Fn(
			&self.store,
			&self.transport,
			"lmEvent",
			"onDidChangeEmbeddingModels",
			"",
			"lm.onDidChangeEmbeddingModels",
			"lm.unregisterOnDidChangeEmbeddingModels",
			"LmNamespace",
			"subscribed to embedding model changes",
			"unsubscribed from embedding model changes",
		)
	}
}
