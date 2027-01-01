//! # Host::Runtime::Activation::Event::ActivationEvent: extension activation event types
//!
//! ## Contract
//!
//! - `Enum::FromStr(<EventStr>) -> Result<Self>`: parses `*`, `onStartup` and
//!   the `onCommand:`, `onLanguage:`, `workspaceContains:`, `onView:`, `onUri:`
//!   and `onFiles:` prefixes; any other string becomes `Custom(<EventStr>)`.
//! - `Enum::ToString(&self) -> String`: formats the variant back to its
//!   `on...:` spelling; `Custom` returns its inner string.
//! - `MUST NOT` fail on an unrecognised string: `FromStr` always returns `Ok`
//!   (mechanism: catch-all `match` arm).
//!
//! ## Limits
//!
//! - `FromStr` uses `trim_start_matches`, so a repeated prefix is stripped more
//!   than once rather than kept in the payload.

pub mod FromStr;

pub mod ImplFromStr;

pub mod ToString;

/// Extension activation event types
#[derive(Debug, Clone, PartialEq, Eq, Hash, Serialize, Deserialize)]
pub enum EventActivationEvent {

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

use serde::{Deserialize, Serialize};
