//! # crate::API::VSCode::CompletionItemProvider::Struct: Completion context
//!
//! ## What this is
//!
//! Completion context
//!
//! ## What it refuses
//!
//! - A second home: this definition lives in this file alone, so it cannot
//!   drift from a copy elsewhere in the module.

use serde::{Deserialize, Serialize};

use crate::API::VSCode::CompletionItemProvider::{
	CompletionItemProvider::Trait as CompletionItemProvider,
	CompletionTriggerKind::Enum as CompletionTriggerKind,
};

/// Completion context
#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct Struct {
	/// How the completion was triggered
	#[serde(rename = "triggerKind")]
	pub trigger_kind:CompletionTriggerKind,

	/// The character that triggered the completion
	#[serde(rename = "triggerCharacter")]
	pub trigger_character:Option<String>,
}
