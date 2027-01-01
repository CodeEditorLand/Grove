//! # Protocol::ProtocolError: protocol errors
//!
//! ## Contract
//!
//! - `ProtocolProtocolError`: connection, serialization, deserialization, invalid-message,
//!   timeout and protocol failures.
//!
//! ## Limits
//!
//! - Display strings come from the `thiserror` attributes only.

/// Protocol error types
#[derive(Debug, thiserror::Error)]
pub enum ProtocolProtocolError {

	/// Connection error
	#[error("Connection error: {0}")]
	ConnectionError(String),

	/// Serialization error
	#[error("Serialization error: {0}")]
	SerializationError(String),

	/// Deserialization error
	#[error("Deserialization error: {0}")]
	DeserializationError(String),

	/// Invalid message error
	#[error("Invalid message: {0}")]
	InvalidMessage(String),

	/// Timeout error
	#[error("Timeout error")]
	Timeout,

	/// Protocol error
	#[error("Protocol error: {0}")]
	ProtocolError(String),
}
