//! # API::VSCode::LanguageSurface::SCMNamespace::Methods::State::InputBox: Create a source-control input box
//!
//! ## Contract
//!
//! - Create a source-control input box.
//!
//! ## Limits
//!
//! - See the item contract below for details.

use crate::API::VSCode::LanguageSurface::SCMNamespace::Struct;

use std::sync::Arc;

use serde_json;

use crate::{Transport::Strategy::Transport::Enum as Transport, dev_log};
use crate::API::VSCode::Contract::{Disposable::Struct as Disposable, ProviderStore::Struct as ProviderStore};

impl Struct {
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
