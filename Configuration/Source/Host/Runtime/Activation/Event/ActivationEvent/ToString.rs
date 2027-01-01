//! # Host::Runtime::Activation::Event::ActivationEvent::ToString: format an event
//!
//! ## Contract
//!
//! - `Enum::ToString(&self) -> String`: formats the variant back to its
//!   `on...:` spelling; `Custom` returns its inner string.
//!
//! ## Limits
//!
//! - Does not validate the payload.

impl EventActivationEvent {

	/// Convert to string representation
	pub fn ToString(&self) -> String {
		match self {
			Self::Startup => "onStartup".to_string(),

			Self::Star => "*".to_string(),

			Self::Command(cmd) => format!("onCommand:{}", cmd),

			Self::Language(lang) => format!("onLanguage:{}", lang),

			Self::WorkSpaceContains(pattern) => {
				format!("workspaceContains:{}", pattern)
			},

			Self::OnView(view) => format!("onView:{}", view),

			Self::OnURI(uri) => format!("onUri:{}", uri),

			Self::OnFiles(pattern) => format!("onFiles:{}", pattern),

			Self::Custom(s) => s.clone(),
		}
	}
}

use super::EventActivationEvent;
