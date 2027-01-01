//! # VSCode::LanguageSurface::LanguageNamespace::Clone: clone shares the namespace state
//!
//! ## Contract
//!
//! - `Clone`: shares the namespace state across clones.
//!
//! ## Limits
//!
//! - See the item contract below for details.

impl Clone for LanguageSurfaceLanguageNamespace {
	fn clone(&self) -> Self {
		Self {
			languages: Arc::clone(&self.languages),

			store: Arc::clone(&self.store),

			transport: self.transport.clone(),
		}
	}
}

use std::sync::Arc;

use super::LanguageSurfaceLanguageNamespace;
