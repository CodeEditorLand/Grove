//! # API::VSCode::CommandSurface::L10nNamespace::Methods::State::LoadBundle: load a JSON bundle from `VSCODE_L10N_BUNDLE` or a `file://` `VSCODE_L10N_URI`; returns `None` when no readable bundle exists
//!
//! ## Contract
//!
//! - load a JSON bundle from `VSCODE_L10N_BUNDLE` or a `file://`
//!   `VSCODE_L10N_URI`; returns `None` when no readable bundle exists.
//!
//! ## Limits
//!
//! - See the item contract below for details.

impl CommandSurfaceL10nNamespace {
	/// Load a JSON bundle from `VSCODE_L10N_BUNDLE` or a `file://`
	/// `VSCODE_L10N_URI`; returns `None` when no readable bundle exists.
	pub(in crate::API::VSCode::CommandSurface::L10nNamespace) fn LoadBundle(
		&self,
	) -> Option<serde_json::Value> {
		let Path = Hosted::Environment::Read::String("VSCODE_L10N_BUNDLE")
			.or_else(|| {
				self.URI().and_then(|URI| {
					URI.strip_prefix("file://").map(String::from).or_else(
						|| {
							if URI.starts_with("file:") {
								Some(URI.clone())
							} else {
								None
							}
						},
					)
				})
			})?;

		let Text =
			Hosted::File::Reads::ReadOptional::Fn(std::path::Path::new(&Path))?;

		let Value: serde_json::Value = serde_json::from_str(&Text).ok()?;

		let mut Object = Value.as_object().cloned()?;

		if !Object
			.get("contents")
			.map(serde_json::Value::is_object)
			.unwrap_or(false)
		{
			let _ =
				Object.insert("contents".to_string(), serde_json::json!({}));
		}

		if !Object.contains_key("uri") {
			let _ =
				Object.insert("uri".to_string(), serde_json::json!(self.URI()));
		}

		Some(serde_json::Value::Object(Object))
	}
}

use std::sync::{Arc, RwLock};

use crate::{
	API::VSCode::CommandSurface::L10nNamespace::CommandSurfaceL10nNamespace,
	Transport::Strategy::Transport::StrategyTransport as Transport,
};
