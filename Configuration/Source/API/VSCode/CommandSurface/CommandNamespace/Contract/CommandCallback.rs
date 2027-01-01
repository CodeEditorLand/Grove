//! # VSCode::CommandSurface::CommandNamespace::Contract::CommandCallback: command callback
//!
//! ## Contract
//!
//! - `ContractCommandCallback`: `Box<dyn Fn(Vec<serde_json::Value>) -> Result<serde_json::Value,
//!   String> + Send + Sync>`.
//!
//! ## Limits
//!
//! - Boxed callback; errors are returned as strings.

/// Command callback type
pub type ContractCommandCallback = Box<
	dyn Fn(Vec<serde_json::Value>) -> Result<serde_json::Value, String>
		+ Send
		+ Sync,

>;
