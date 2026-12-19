//! # Host::Activation::ActivationEvent: extension activation event types
//!
//! ## Contract
//!
//! - `ActivationEvent::FromStr(<EventStr>) -> Result<Self>`: parses `*` and
//!   the `onCommand:`, `onLanguage:`, `workspaceContains:`, `onView:`,
//!   `onUri:` and `onFiles:` prefixes; any other string becomes
//!   `Custom(<EventStr>)`.
//! - `ActivationEvent::ToString(&self) -> String`: formats the variant back to
//!   its `on...:` spelling; `Custom` returns its inner string.
//! - `MUST NOT` fail on an unrecognised string: `FromStr` always returns `Ok`
//!   (mechanism: catch-all `match` arm).
//!
//! ## Limits
//!
//! - `FromStr` does not recognise `onStartup`; that spelling parses as
//!   `Custom("onStartup")`.
//! - `ToString` formats `Startup` as `onStartup`, so `Startup` does not
//!   round-trip through `FromStr`.

use anyhow::Result;
use serde::{Deserialize, Serialize};

/// Extension activation event types
#[derive(Debug, Clone, PartialEq, Eq, Hash, Serialize, Deserialize)]
pub enum ActivationEvent {
	/// Activate when the extension host starts up
	Startup,

	/// Activate when a specific command is executed
	Command(String),

	/// Activate when a specific language is detected
	Language(String),

	/// Activate when a workspace of a specific type is opened
	WorkSpaceContains(String),

	/// Activate when specific content type is viewed
	OnView(String),

	/// Activate when a URI scheme is used
	OnURI(String),

	/// Activate when specific file patterns match
	OnFiles(String),

	/// Custom activation event
	Custom(String),

	/// Activate on any event (always active)
	Star,
}

impl ActivationEvent {
	/// Parse an activation event from a string
	pub fn FromStr(event_str:&str) -> Result<Self> {
		match event_str {
			"*" => Ok(Self::Star),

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

impl std::str::FromStr for ActivationEvent {
	type Err = anyhow::Error;

	fn from_str(s:&str) -> Result<Self, Self::Err> { Self::FromStr(s) }
}
