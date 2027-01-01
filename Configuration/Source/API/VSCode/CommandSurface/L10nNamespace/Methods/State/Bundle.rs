//! # API::VSCode::CommandSurface::L10nNamespace::Methods::State::Bundle: Return the localization bundle for the extension
//!
//! ## Contract
//!
//! - Return the localization bundle for the extension.
//!
//! ## Limits
//!
//! - See the item contract below for details.

impl CommandSurfaceL10nNamespace {

	/// Return the localization bundle for the extension.
	pub fn Bundle(&self) -> serde_json::Value {
		if let Ok(Cache) = self.bundle.read() {
			if let Some(Bundle) = Cache.as_ref() {
				return Bundle.clone();
			}
		}

		let Bundle = self.LoadBundle().unwrap_or_else(|| {
			serde_json::json!({
				"contents": {},
				"uri": self.URI(),
			})
		});

		if let Ok(mut Cache) = self.bundle.write() {
			*Cache = Some(Bundle.clone());
		}

		Bundle
	}
}

use std::sync::{Arc, RwLock};

use crate::{
	API::VSCode::CommandSurface::L10nNamespace::CommandSurfaceL10nNamespace,
	Transport::Strategy::Transport::StrategyTransport as Transport,
};
