//! # API::VSCode::CommandSurface::L10nNamespace::Test: namespace tests
//!
//! ## Contract
//!
//! - namespace tests.
//!
//! ## Limits
//!
//! - See the item contract below for details.

#[cfg(test)]
mod Test {

	#[test]
	fn TSubstitutesPositionalArguments() {
		let Namespace = L10nNamespace::new();

		assert_eq!(
			Namespace.T(
				"Open {0} in {1}",
				&[serde_json::json!("main.rs"), serde_json::json!("editor")]
			),
			"Open main.rs in editor"
		);

		assert_eq!(Namespace.T("No placeholders", &[]), "No placeholders");
	}

	#[test]
	fn BundleIsAnObjectWithContents() {
		let Bundle = L10nNamespace::new().Bundle();

		assert!(Bundle.get("contents").map(|V| V.is_object()).unwrap_or(false));
	}

	use crate::API::VSCode::CommandSurface::L10nNamespace::Struct as L10nNamespace;
	use std::sync::{Arc, RwLock};

use crate::Transport::Strategy::Transport::Enum as Transport;
}
