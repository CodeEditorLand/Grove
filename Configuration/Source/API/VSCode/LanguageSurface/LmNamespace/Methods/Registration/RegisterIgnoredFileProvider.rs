//! # API::VSCode::LanguageSurface::LmNamespace::Methods::Registration::RegisterIgnoredFileProvider: Register an ignored-file provider
//!
//! ## Contract
//!
//! - Register an ignored-file provider.
//!
//! ## Limits
//!
//! - See the item contract below for details.

impl Struct {

	/// Register an ignored-file provider.
	pub fn RegisterIgnoredFileProvider(&self, ID:&str) -> Disposable {
		crate::API::VSCode::Contract::Registration::Register::Fn(
			&self.store,

			&self.transport,

			"lmIgnoredFileProvider",

			ID,

			"",

			"lm.registerIgnoredFileProvider",

			"lm.unregisterIgnoredFileProvider",

			"LmNamespace",

			"registered ignored file provider",

			"unregistered ignored file provider",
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
