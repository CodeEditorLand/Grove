//! # VSCode::ExtensionSurface::Environment::Methods::Identity::Language: Get the display language identifier
//!
//! ## Contract
//!
//! - Get the display language identifier.
//!
//! ## Limits
//!
//! - See the item contract below for details.

impl ExtensionSurfaceEnvironment {

	/// Get the display language identifier.
	pub fn Language(&self) -> String {
		if let Some(Language) =
			Hosted::Environment::Read::String("VSCODE_LANGUAGE")

		{
			if !Language.is_empty() {
				return Language;
			}
		}

		for Name in ["LANG", "LC_ALL", "LC_MESSAGES"] {
			if let Some(Value) = Hosted::Environment::Read::String(Name) {
				let Base = Value
					.split('.')
					.next()
					.unwrap_or("")
					.split('@')
					.next()
					.unwrap_or("")
					.replace('_', "-");

				if !Base.is_empty()

					&& Base.as_str() != "C"
					&& Base.as_str() != "POSIX"
				{
					return Base;
				}
			}
		}

		"en".to_string()
	}
}

use std::sync::Arc;

use serde_json;

use crate::{
	API::VSCode::ExtensionSurface::Environment::ExtensionSurfaceEnvironment,
	Transport::Strategy::Transport::StrategyTransport as Transport,
	dev_log,
};
