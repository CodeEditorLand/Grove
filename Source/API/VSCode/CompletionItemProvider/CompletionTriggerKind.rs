//! # crate::API::VSCode::CompletionItemProvider::CompletionTriggerKind: Completion trigger kind
//!
//! ## What this is
//!
//! Completion trigger kind
//!
//! ## What it refuses
//!
//! - A second home: this definition lives in this file alone, so it
//!   cannot drift from a copy elsewhere in the module.

use crate::API::VSCode::CompletionItemProvider::CompletionItemProvider::CompletionItemProvider;

use serde::{Deserialize, Serialize};

/// Completion trigger kind
#[derive(Debug, Clone, Copy, PartialEq, Eq, Hash, Serialize, Deserialize)]
pub enum CompletionTriggerKind {
	/// Completion was triggered by typing an identifier
	#[serde(rename = "Invoke")]
	Invoke = 0,

	/// Completion was triggered by a trigger character
	#[serde(rename = "TriggerCharacter")]
	TriggerCharacter = 1,

	/// Completion was re-triggered
	#[serde(rename = "TriggerForIncompleteCompletions")]
	TriggerForIncompleteCompletions = 2,
}
