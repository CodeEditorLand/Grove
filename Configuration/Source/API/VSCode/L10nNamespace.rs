//! # VSCode::L10nNamespace: the `l10n` API surface
//!
//! ## Contract
//!
//! - `new() -> Self` / `NewWithTransport(<Transport>) -> Self`: build the
//!   namespace with an optional transport.
//! - `T(<Message>, <Args>) -> String`: substitutes `{0}`, `{1}`, ... in
//!   `<Message>` with the string form of each argument; when the loaded
//!   bundle's `contents` maps `<Message>` to a translation, that translation
//!   is substituted instead.
//! - `Bundle() -> serde_json::Value`: returns the extension's localization
//!   bundle object. It loads a JSON bundle from `VSCODE_L10N_BUNDLE` (or a
//!   `file://` `VSCODE_L10N_URI`) when readable and well-formed; otherwise it
//!   returns the synthesized `{ contents: {}, uri }` shape.
//! - `Uri() -> Option<String>`: returns `VSCODE_L10N_URI` when set.
//! - `MUST` keep `T` total: a missing argument placeholder is left untouched.
//!
//! ## Limits
//!
//! - Reads the bundle once and caches it per facade; a malformed or unreadable
//!   file falls back to the synthesized bundle rather than failing. Only the
//!   `contents` object and `uri` field are interpreted; other bundle metadata
//!   is passed through unchanged.

use std::sync::{Arc, RwLock};

use crate::Transport::Strategy::Transport;

/// Localization namespace - the `vscode.l10n` surface.
#[derive(Debug, Clone)]
pub struct L10nNamespace {
	/// Optional transport to Mountain for forwarding requests.
	transport:Option<Arc<Transport>>,

	/// Cached localization bundle loaded from the environment.
	bundle:Arc<RwLock<Option<serde_json::Value>>>,
}

impl L10nNamespace {
	/// Create a new L10nNamespace instance (local only).
	pub fn new() -> Self {
		Self { bundle:Arc::new(RwLock::new(None)), transport:None }
	}

	/// Create a new L10nNamespace wired to a Mountain transport.
	pub fn NewWithTransport(transport:Arc<Transport>) -> Self {
		Self {
			bundle:Arc::new(RwLock::new(None)),

			transport:Some(transport),
		}
	}

	/// Translate `message`, substituting positional `{n}` placeholders.
	pub fn T(&self, message:&str, args:&[serde_json::Value]) -> String {
		let mut Out = self
			.Bundle()
			.get("contents")
			.and_then(|Contents| Contents.get(message))
			.and_then(serde_json::Value::as_str)
			.map(String::from)
			.unwrap_or_else(|| message.to_string());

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
		if let Ok(Cache) = self.bundle.read() {
			if let Some(Bundle) = Cache.as_ref() {
				return Bundle.clone();
			}
		}

		let Bundle = self.LoadBundle().unwrap_or_else(|| {
			serde_json::json!({
				"contents": {},
				"uri": self.Uri(),
			})
		});

		if let Ok(mut Cache) = self.bundle.write() {
			*Cache = Some(Bundle.clone());
		}

		Bundle
	}

	/// Prime the cached localization bundle.
	pub fn PrimeBundle(&self, bundle:serde_json::Value) {
		if let Ok(mut Cache) = self.bundle.write() {
			*Cache = Some(bundle);
		}
	}

	/// Load a JSON bundle from `VSCODE_L10N_BUNDLE` or a `file://`
	/// `VSCODE_L10N_URI`; returns `None` when no readable bundle exists.
	fn LoadBundle(&self) -> Option<serde_json::Value> {
		let Path = std::env::var("VSCODE_L10N_BUNDLE").ok().or_else(|| {
			self.Uri().and_then(|Uri| {
				Uri.strip_prefix("file://").map(String::from).or_else(|| {
					if Uri.starts_with("file:") {
						Some(Uri.clone())
					} else {
						None
					}
				})
			})
		})?;

		let Text = std::fs::read_to_string(&Path).ok()?;

		let Value:serde_json::Value = serde_json::from_str(&Text).ok()?;

		let mut Object = Value.as_object().cloned()?;

		if !Object
			.get("contents")
			.map(serde_json::Value::is_object)
			.unwrap_or(false)
		{
			let _ = Object.insert(
				"contents".to_string(),
				serde_json::json!({}),
			);
		}

		if !Object.contains_key("uri") {
			let _ = Object.insert("uri".to_string(), serde_json::json!(self.Uri()));
		}

		Some(serde_json::Value::Object(Object))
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
}
