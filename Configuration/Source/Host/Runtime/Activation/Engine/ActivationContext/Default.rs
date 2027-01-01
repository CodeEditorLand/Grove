//! # Host::Runtime::Activation::Engine::ActivationContext::Default: the empty context
//!
//! ## Contract
//!
//! - `Default::default() -> Struct`: returns the all-`None`, `false`, `Null`
//!   context with an empty `Environment` map.
//!
//! ## Limits
//!
//! - Does not inspect the workspace or active editor.

impl Default for EngineActivationContext {
	fn default() -> Self {
		Self {
			active_editor: false,

			additional_data: serde_json::Value::Null,

			current_file: None,

			Environment: BBTreeMap::new(),

			language_id: None,

			workspace_path: None,
		}
	}
}

use bbtree::unsync::BBTreeMap;

use super::EngineActivationContext;
