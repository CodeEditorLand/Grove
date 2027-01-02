//! # API::VSCode::LanguageSurface::SCMNamespace::Methods::Registration::RegisterSourceControl: register a source control with `ID` and `Label`; returns a `Disposable` that removes the registration and forwards the disposal
//!
//! ## Contract
//!
//! - register a source control with `ID` and `Label`; returns a `Disposable`
//!   that removes the registration and forwards the disposal.
//!
//! ## Limits
//!
//! - See the item contract below for details.

impl LanguageSurfaceSCMNamespace {
	/// Register a source control with `ID` and `Label`; returns a `Disposable`
	/// that removes the registration and forwards the disposal.
	pub fn RegisterSourceControl(&self, ID: &str, Label: &str) -> Disposable {
		crate::API::VSCode::Contract::Registration::Register::Fn(
			&self.store,
			&self.transport,
			"scm",
			ID,
			Label,
			"scm.createSourceControl",
			"scm.disposeSourceControl",
			"SCMNamespace",
			"registered source control",
			"disposed source control",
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
