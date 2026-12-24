//! # API::VSCode::LanguageSurface::LmNamespace::Methods::Registration::RegisterTool: Register a language-model tool
//!
//! ## Contract
//!
//! - Register a language-model tool.
//!
//! ## Limits
//!
//! - See the item contract below for details.

impl Struct {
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

use crate::API::VSCode::LanguageSurface::LmNamespace::Struct;

use std::sync::Arc;

use serde_json;

use crate::API::VSCode::Contract::{Disposable::Struct as Disposable, ProviderStore::Struct as ProviderStore};
use crate::{Transport::Strategy::Transport::Enum as Transport, dev_log};
