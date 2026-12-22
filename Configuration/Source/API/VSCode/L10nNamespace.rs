//! # VSCode::L10nNamespace: the `l10n` API surface
//!
//! ## Contract
//!
//! - `new() -> Self` / `NewWithTransport(<Transport>) -> Self`: build the
//!   namespace with an optional transport.
//! - `T(<Message>, <Args>) -> String`: substitutes `{0}`, `{1}`, ... in
//!   `<Message>` with the string form of each argument.
//! - `Bundle() -> serde_json::Value`: returns the extension's localization
//!   bundle object (empty `contents`, `uri` from `VSCODE_L10N_URI` when set).
//! - `Uri() -> Option<String>`: returns `VSCODE_L10N_URI` when set.
//! - `MUST` keep `T` total: a missing argument placeholder is left untouched.
//!
//! ## Limits
//!
//! - Does not load `.l10n.json` bundles from disk; the bundle is synthesized
//!   from the environment and `T` performs only positional substitution.

use std::sync::Arc;

use crate::Transport::Strategy::Transport;

/// Localization namespace - the `vscode.l10n` surface.
#[derive(Debug, Clone)]
pub struct L10nNamespace {

	/// Optional transport to Mountain for forwarding requests.
	transport:Option<Arc<Transport>>,
}

impl L10nNamespace {

	/// Create a new L10nNamespace instance (local only).
	pub fn new() -> Self { Self { transport:None } }

	/// Create a new L10nNamespace wired to a Mountain transport.
	pub fn NewWithTransport(transport:Arc<Transport>) -> Self {
		Self { transport:Some(transport) }
	}

	/// Translate `message`, substituting positional `{n}` placeholders.
	pub fn T(&self, message:&str, args:&[serde_json::Value]) -> String {
		let mut Out = message.to_string();

		for (Index, Arg) in args.iter().enumerate() {
			let Replacement = match Arg {
				serde_json::Value::String(Text) => Text.clone(),

				Other => Other.to_string(),
			};

			Out = Out.replace(&format!("{{{}}}", Index), &Replacement);
		}

		Out
	}

	/// Return the localization bundle for the extension.
	pub fn Bundle(&self) -> serde_json::Value {
		serde_json::json!({
			"contents": {},
			"uri": self.Uri(),
		})
	}

	/// Return the bundle URI from `VSCODE_L10N_URI`, if set.
	pub fn Uri(&self) -> Option<String> {
		std::env::var("VSCODE_L10N_URI").ok()
	}
}

impl Default for L10nNamespace {

	fn default() -> Self { Self::new() }
}

#[cfg(test)]
mod Test {
	use super::*;

	#[test]
	fn TSubstitutesPositionalArguments() {
		let Namespace = L10nNamespace::new();

		assert_eq!(
			Namespace.T(
				"Open {0} in {1}",

				&[
					serde_json::json!("main.rs"),

					serde_json::json!("editor")
				]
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
}
