//! # VSCode::ExtensionSurface::Environment::Methods::Capabilities::IsTelemetryEnabled: Whether telemetry is enabled
//!
//! ## Contract
//!
//! - Whether telemetry is enabled.
//!
//! ## Limits
//!
//! - See the item contract below for details.

impl Struct {
	/// Whether telemetry is enabled.
	pub fn IsTelemetryEnabled(&self) -> bool {
		std::env::var("VSCODE_TELEMETRY_ENABLED")
			.map(|Value| Hosted::Text::Flag::Parse(&Value).unwrap_or(true))
			.unwrap_or(true)
	}
}

use std::sync::Arc;

use serde_json;

use crate::{
	API::VSCode::ExtensionSurface::Environment::Struct,
	Transport::Strategy::Transport::Enum as Transport,
	dev_log,
};
