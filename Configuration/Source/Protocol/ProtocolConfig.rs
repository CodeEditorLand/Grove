//! # Protocol::ProtocolConfig: protocol configuration
//!
//! ## Contract
//!
//! - `ProtocolConfiguration`: the protocol version and Mountain endpoint.
//! - `Default`: version `1.0.0` and endpoint `ws://127.0.0.1:5051`
//!   (`DefaultMountainEndpoint` from the generated DebugREPL row).
//! - `Methods::New::new()` and the `WithMountainEndpoint` builder set the
//!   fields.
//! - Heartbeat timing belongs to `SpineConnection::HeartbeatConfig`
//!   (`HeartbeatConfiguration`, 30 s interval, 3 missed); transport timeouts
//!   and keepalive belong to `Transport::TransportConfig`/`Transport::Limit`.
//!   This record carries no duplicate timeout, heartbeat, buffer, TLS or
//!   compression settings.
//!
//! ## Limits
//!
//! - Plain data record; no validation.

pub mod Default;

pub mod Methods;

/// Protocol configuration
#[derive(Debug, Clone)]
pub struct ProtocolConfiguration {
	/// Protocol version
	pub version: String,

	/// Mountain endpoint
	pub mountain_endpoint: String,
}
