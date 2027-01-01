//! # Protocol::SpineConnection::ConnectionState: connection lifecycle
//!
//! ## Contract
//!
//! - `SpineConnectionConnectionState`: `Disconnected`, `Connecting`,
//!   `Connected` and `Error`.
//!
//! ## Limits
//!
//! - State only; no transitions are enforced here.

/// Connection state for Spine connection
#[derive(Debug, Clone, Copy, PartialEq)]
pub enum SpineConnectionConnectionState {
	/// Disconnected from Spine
	Disconnected,

	/// Currently connecting to Spine
	Connecting,

	/// Connected to Spine
	Connected,

	/// Error state
	Error,
}
