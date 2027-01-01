//! # Host::Runtime::Activation::Event::ActivationEvent::FromStr: parse an event
//!
//! ## Contract
//!
//! - `Enum::FromStr(<EventStr>) -> Result<Self>`: parses `*`, `onStartup` and
//!   the `onCommand:`, `onLanguage:`, `workspaceContains:`, `onView:`, `onUri:`
//!   and `onFiles:` prefixes; any other string becomes `Custom(<EventStr>)`.
//! - `MUST NOT` fail on an unrecognised string: `FromStr` always returns `Ok`
//!   (mechanism: catch-all `match` arm).
//!
//! ## Limits
//!
//! - Uses `trim_start_matches`, so a repeated prefix is stripped more than
//!   once.

impl EventActivationEvent {

	/// Parse an activation event from a string
	pub fn FromStr(event_str:&str) -> Result<Self> {
		match event_str {
			"*" => Ok(Self::Star),

			"onStartup" => Ok(Self::Startup),

			e if e.starts_with("onCommand:") => {
				Ok(Self::Command(
					e.trim_start_matches("onCommand:").to_string(),
				))
			},

			e if e.starts_with("onLanguage:") => {
				Ok(Self::Language(
					e.trim_start_matches("onLanguage:").to_string(),
				))
			},

			e if e.starts_with("workspaceContains:") => {
				Ok(Self::WorkSpaceContains(
					e.trim_start_matches("workspaceContains:").to_string(),
				))
			},

			e if e.starts_with("onView:") => {
				Ok(Self::OnView(e.trim_start_matches("onView:").to_string()))
			},

			e if e.starts_with("onUri:") => {
				Ok(Self::OnURI(e.trim_start_matches("onUri:").to_string()))
			},

			e if e.starts_with("onFiles:") => {
				Ok(Self::OnFiles(e.trim_start_matches("onFiles:").to_string()))
			},

			_ => Ok(Self::Custom(event_str.to_string())),
		}
	}
}

use anyhow::Result;

use super::EventActivationEvent;
