//! # API::VSCode::CommandSurface::L10nNamespace::Methods::State::PrimeBundle: Prime the cached localization bundle
//!
//! ## Contract
//!
//! - Prime the cached localization bundle.
//!
//! ## Limits
//!
//! - See the item contract below for details.

impl CommandSurfaceL10nNamespace {

	/// Prime the cached localization bundle.
	pub fn PrimeBundle(&self, bundle:serde_json::Value) {
		if let Ok(mut Cache) = self.bundle.write() {
			*Cache = Some(bundle);
		}
	}
}

use std::sync::{Arc, RwLock};

use crate::{
	API::VSCode::CommandSurface::L10nNamespace::CommandSurfaceL10nNamespace,
	Transport::Strategy::Transport::StrategyTransport as Transport,
};
