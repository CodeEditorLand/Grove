//! # Protocol::MessageType: Spine message kinds
//!
//! ## Contract
//!
//! - `ProtocolMessageType`: `Heartbeat` (0), `Register` (1), `Unregister` (2), `Event` (3),
//!   `Request` (4), `Response` (5) and `Error` (6).
//! - `AsU32` and `FromU32` map the seven variants to `0..=6`; `FromU32` returns
//!   `None` outside that range.
//!
//! ## Limits
//!
//! - Refuses an unknown numeric message type (mechanism: `Option`).

pub mod AsU32;

pub mod FromU32;

/// Message types for Spine protocol
#[derive(Debug, Clone, Copy, PartialEq, Eq, Hash)]
pub enum ProtocolMessageType {

	/// Heartbeat message
	Heartbeat = 0,

	/// Registration message
	Register = 1,

	/// Unregistration message
	Unregister = 2,

	/// Event message
	Event = 3,

	/// Request message
	Request = 4,

	/// Response message
	Response = 5,

	/// Error message
	Error = 6,
}
