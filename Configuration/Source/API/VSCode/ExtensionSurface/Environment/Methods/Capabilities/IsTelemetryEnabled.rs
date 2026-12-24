//! # VSCode::ExtensionSurface::Environment::Methods::Capabilities::IsTelemetryEnabled: Whether telemetry is enabled
//!
//! ## Contract
//!
//! - Whether telemetry is enabled.
//!
//! ## Limits
//!
//! - See the item contract below for details.

use crate::API::VSCode::ExtensionSurface::Environment::Struct;

use std::sync::Arc;

use serde_json;

use crate::{Transport::Strategy::Transport::Enum as Transport, dev_log};

impl Struct {
	/// Whether telemetry is enabled.
	pub fn IsTelemetryEnabled(&self) -> bool {
		std::env::var("VSCODE_TELEMETRY_ENABLED")
			.map(|Value| Value != "0" && !Value.eq_ignore_ascii_case("false"))
			.unwrap_or(true)
	}
}
