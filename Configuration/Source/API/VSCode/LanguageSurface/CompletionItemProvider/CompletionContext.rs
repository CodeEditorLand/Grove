//! # VSCode::LanguageSurface::CompletionItemProvider::CompletionContext: completion context
//!
//! ## Contract
//!
//! - `Struct`: the `trigger_kind` and optional `trigger_character` that caused
//!   a completion request.
//! - `MUST` serialize the fields under `triggerKind` and `triggerCharacter`.
//!
//! ## Limits
//!
//! - Carries no document position or provider state.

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

use serde::{Deserialize, Serialize};

use crate::API::VSCode::LanguageSurface::CompletionItemProvider::{
	CompletionItemProvider::Trait as CompletionItemProvider,
	CompletionTriggerKind::Enum as CompletionTriggerKind,
};
