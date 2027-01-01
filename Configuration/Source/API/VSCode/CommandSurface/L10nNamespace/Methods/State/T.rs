//! # API::VSCode::CommandSurface::L10nNamespace::Methods::State::T: Translate `message`, substituting positional `{n}` placeholders
//!
//! ## Contract
//!
//! - Translate `message`, substituting positional `{n}` placeholders.
//!
//! ## Limits
//!
//! - See the item contract below for details.

impl CommandSurfaceL10nNamespace {
	/// Translate `message`, substituting positional `{n}` placeholders.
	pub fn T(&self, message: &str, args: &[serde_json::Value]) -> String {
		let mut Out = self
			.Bundle()
			.get("contents")
			.and_then(|Contents| Contents.get(message))
			.and_then(serde_json::Value::as_str)
			.map(String::from)
			.unwrap_or_else(|| message.to_string());

		for (Index, Arg) in args.iter().enumerate() {
			Out = Out.replace(
				&format!("{{{}}}", Index),
				&(match Arg {
					serde_json::Value::String(Text) => Text.clone(),

					Other => Other.to_string(),
				}),
			);
		}

		Out
	}
}

use std::sync::{Arc, RwLock};

use crate::{
	API::VSCode::CommandSurface::L10nNamespace::CommandSurfaceL10nNamespace,
	Transport::Strategy::Transport::StrategyTransport as Transport,
};
