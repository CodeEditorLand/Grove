//! # Transport::Channel::gRPCTransport::gRPCTransportError: gRPC errors
//!
//! ## Contract
//!
//! - `gRPCTransportgRPCTransportError`: connection, send, receive,
//!   not-connected, timeout and generic gRPC failures.
//! - `IsConnectionLost`: true for `NotConnected` and `ConnectionFailed`.
//! - `FromTransportError` / `FromStatus`: map tonic errors into
//!   `gRPCTransportgRPCTransportError`.
//!
//! ## Limits
//!
//! - Display strings come from the `thiserror` attributes only.

pub mod FromStatus;

pub mod FromTransportError;

pub mod IsConnectionLost;

/// gRPC transport error variants.
#[derive(Debug, thiserror::Error)]
pub enum gRPCTransportgRPCTransportError {
	/// Failed to establish connection to gRPC server
	#[error("Connection failed: {0}")]
	ConnectionFailed(String),

	/// Failed to send message to gRPC server
	#[error("Send failed: {0}")]
	SendFailed(String),

	/// Failed to receive message from gRPC server
	#[error("Receive failed: {0}")]
	ReceiveFailed(String),

	/// Transport is not connected
	#[error("Not connected")]
	NotConnected,

	/// Operation timed out
	#[error("Timeout")]
	Timeout,

	/// Generic gRPC error
	#[error("gRPC error: {0}")]
	Error(String),
}
