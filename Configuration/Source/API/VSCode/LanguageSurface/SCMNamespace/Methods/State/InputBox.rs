//! # API::VSCode::LanguageSurface::SCMNamespace::Methods::State::InputBox: Create a source-control input box
//!
//! ## Contract
//!
//! - Create a source-control input box.
//!
//! ## Limits
//!
//! - See the item contract below for details.

impl LanguageSurfaceSCMNamespace {

	/// Create a source-control input box.
	pub fn InputBox(&self, ID:&str) -> Disposable {
		crate::API::VSCode::Contract::Registration::Register::Fn(
			&self.store,

			&self.transport,

			"scmInputBox",

			ID,

			"",

			"scm.inputBox",

			"scm.disposeInputBox",

			"SCMNamespace",

			"created scm input box",

			"disposed scm input box",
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
		LanguageSurface::SCMNamespace::LanguageSurfaceSCMNamespace,
	},
	Transport::Strategy::Transport::StrategyTransport as Transport,
	dev_log,
};
