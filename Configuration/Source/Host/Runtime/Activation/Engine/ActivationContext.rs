//! # Host::Runtime::Activation::Engine::ActivationContext: context passed to extensions
//!
//! ## Contract
//!
//! - `Struct::default() -> Self`: returns the all-`None`, `false`, `Null`
//!   context with an empty `Environment` map.
//! - `MUST` serialize `Environment` under the external key `"environment"`.
//!
//! ## Limits
//!
//! - Nothing at this level: plain data struct; `ActivationEngine` owns
//!   constructing it.

pub mod Default;

/// Activation context passed to extensions
#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct EngineActivationContext {
	/// Workspace root path
	pub workspace_path: Option<PathBuf>,

	/// Current file path
	pub current_file: Option<PathBuf>,

	/// Current language ID
	pub language_id: Option<String>,

	/// Active editor
	pub active_editor: bool,

	/// Environment variables
	#[serde(rename = "environment")]
	pub Environment: BBTreeMap<String, String>,

	/// Additional context data
	pub additional_data: serde_json::Value,
}

use std::path::PathBuf;

use serde::{Deserialize, Serialize};
use bbtree::unsync::BBTreeMap;
