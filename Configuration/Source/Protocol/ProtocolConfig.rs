//! # Protocol::ProtocolConfig: protocol configuration
//!
//! ## Contract
//!
//! - `ProtocolConfiguration`: version, Mountain endpoint, connection timeout,
//!   heartbeat interval, message buffer size, TLS and compression flags.
//! - `Default`: version `1.0.0`, endpoint `ws://127.0.0.1:5051`, 5000 ms
//!   timeout, 30 s heartbeat and 8192-byte buffer; TLS and compression
//!   disabled.
//! - `Methods::New::new()` and the `With*` builders set the fields.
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

	/// Connection timeout
	pub connection_timeout_ms: u64,

	/// Heartbeat interval
	pub heartbeat_interval_sec: u64,

	/// Message buffer size
	pub message_buffer_size: usize,

	/// Enable TLS
	pub enable_tls: bool,

	/// Enable compression
	pub enable_compression: bool,
}
