//! # crate::API::VSCode::CompletionItemProvider::CompletionContext: Completion context
//!
//! ## What this is
//!
//! Completion context
//!
//! ## What it refuses
//!
//! - A second home: this definition lives in this file alone, so it
//!   cannot drift from a copy elsewhere in the module.

use crate::API::VSCode::CompletionItemProvider::CompletionTriggerKind::CompletionTriggerKind;
use crate::API::VSCode::CompletionItemProvider::CompletionItemProvider::CompletionItemProvider;

use serde::{Deserialize, Serialize};

/// Completion context
#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct CompletionContext {
	/// How the completion was triggered
	#[serde(rename = "triggerKind")]
	pub trigger_kind:CompletionTriggerKind,

	/// The character that triggered the completion
	#[serde(rename = "triggerCharacter")]
	pub trigger_character:Option<String>,
}
