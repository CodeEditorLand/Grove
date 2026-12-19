//! # Host::Activation::ActivationContext: context passed to extensions
//!
//! ## What this is
//!
//! The serializable activation context handed to an extension: optional
//! workspace path, current file and language id, active-editor flag,
//! environment map and additional JSON data, with a `Default`.
//!
//! ## What it refuses
//!
//! - Nothing at this level: it is a plain data struct; the activation engine
//!   owns constructing it.

use std::{collections::HashMap, path::PathBuf};

use serde::{Deserialize, Serialize};

/// Activation context passed to extensions
#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct ActivationContext {
	/// Workspace root path
	pub workspace_path:Option<PathBuf>,

	/// Current file path
	pub current_file:Option<PathBuf>,

	/// Current language ID
	pub language_id:Option<String>,

	/// Active editor
	pub active_editor:bool,

	/// Environment variables
	#[serde(rename = "environment")]
	pub Environment:HashMap<String, String>,

	/// Additional context data
	pub additional_data:serde_json::Value,
}

impl Default for ActivationContext {
	fn default() -> Self {
		Self {
			active_editor:false,

			additional_data:serde_json::Value::Null,

			current_file:None,

			Environment:HashMap::new(),

			language_id:None,

			workspace_path:None,
		}
	}
}
