//! # Protocol::Constants::DefaultMountainEndpoint: Default Mountain Mist WebSocket endpoint
//!
//! ## Contract
//!
//! - Default Mountain Mist WebSocket endpoint and `ProtocolConfig` default
//!   endpoint: `ws://` plus the generated
//!   `Common::Generated::Endpoint::MountainDebugREPL_DefaultAddress`
//!   (`ws://127.0.0.1:5051`), the port Mountain's WebSocket transport serves on
//!   when `TierWebSocket=Mist`.
//!
//! ## Limits
//!
//! - See the item contract below for details.

/// Default Mountain Mist WebSocket endpoint, built once from the generated
/// `MountainDebugREPL_DefaultAddress` endpoint row.
pub fn Fn() -> &'static str {
	static Endpoint: std::sync::OnceLock<String> = std::sync::OnceLock::new();

	Endpoint.get_or_init(|| {
		format!(
			"ws://{}",
			Common::Generated::Endpoint::MountainDebugREPL_DefaultAddress
		)
	})
}
