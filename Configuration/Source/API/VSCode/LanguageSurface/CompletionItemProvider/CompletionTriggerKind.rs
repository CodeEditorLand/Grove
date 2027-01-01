//! # VSCode::LanguageSurface::CompletionItemProvider::CompletionTriggerKind: trigger kind
//!
//! ## Contract
//!
//! - `CompletionItemProviderCompletionTriggerKind`: completion trigger kind
//!   with discriminants `0`-`2`, serialized as `Invoke`, `TriggerCharacter` and
//!   `TriggerForIncompleteCompletions`.
//!
//! ## Limits
//!
//! - Defines only the three trigger kinds; it does not decide which kind a
//!   request carries.

/// How completion was triggered.
#[derive(Debug, Clone, Copy, PartialEq, Eq, Hash, Serialize, Deserialize)]
pub enum CompletionItemProviderCompletionTriggerKind {
	/// Completion was triggered by invoking it explicitly.
	#[serde(rename = "Invoke")]
	Invoke = 0,

	/// Completion was triggered by a trigger character.
	#[serde(rename = "TriggerCharacter")]
	TriggerCharacter = 1,

	/// Completion was triggered to complete incomplete completions.
	#[serde(rename = "TriggerForIncompleteCompletions")]
	TriggerForIncompleteCompletions = 2,
}

use serde::{Deserialize, Serialize};

use crate::API::VSCode::LanguageSurface::CompletionItemProvider::CompletionItemProvider;
