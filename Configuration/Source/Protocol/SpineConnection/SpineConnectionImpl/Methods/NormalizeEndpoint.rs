//! # Protocol::SpineConnection::SpineConnectionImpl::Methods::NormalizeEndpoint: map a configured endpoint onto its WebSocket URL
//!
//! ## Contract
//!
//! - `Struct::NormalizeEndpoint(<Endpoint>) -> String`: trims whitespace and
//!   returns a `ws://`/`wss://` URL. `ws://` and `wss://` are preserved,
//!   `http://`/`https://` map to `ws://`/`wss://`, and a bare `host:port`
//!   becomes `ws://host:port`. An empty value stays empty.
//!
//! ## Limits
//!
//! - Pure string mapping; it does not parse or validate the host or port.

impl SpineConnectionSpineConnectionImpl {

	/// Maps a configured Mountain endpoint onto its WebSocket URL.
	pub(in crate::Protocol::SpineConnection) fn NormalizeEndpoint(
		Endpoint:&str,
	) -> String {
		let Trimmed = Endpoint.trim();

		if Trimmed.is_empty() {
			return String::new();
		}

		if let Some(Rest) = Trimmed.strip_prefix("http://") {
			return format!("ws://{}", Rest);
		}

		if let Some(Rest) = Trimmed.strip_prefix("https://") {
			return format!("wss://{}", Rest);
		}

		if Trimmed.starts_with("ws://") || Trimmed.starts_with("wss://") {
			return Trimmed.to_string();
		}

		format!("ws://{}", Trimmed)
	}
}

use super::super::SpineConnectionSpineConnectionImpl;
