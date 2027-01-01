//! # WASM::Bridge::HostBridge::Contract::Error::BridgeError: host bridge error enum
//!
//! ## Contract
//!
//! - `ErrorBridgeError`: function-not-found, invalid-signature, serialization,
//!   deserialization, host-function, timeout and bridge-closed failures.
//!
//! ## Limits
//!
//! - Display strings come from the `thiserror` attributes only.

/// Host bridge error types
#[derive(Debug, thiserror::Error)]
pub enum ErrorBridgeError {

	/// Function not found error
	#[error("Function not found: {0}")]
	FunctionNotFound(String),

	/// Invalid function signature error
	#[error("Invalid function signature: {0}")]
	InvalidSignature(String),

	/// Serialization failed error
	#[error("Serialization failed: {0}")]
	SerializationError(String),

	/// Deserialization failed error
	#[error("Deserialization failed: {0}")]
	DeserializationError(String),

	/// Host function error
	#[error("Host function error: {0}")]
	HostFunctionError(String),

	/// Communication timeout error
	#[error("Communication timeout")]
	Timeout,

	/// Bridge closed error
	#[error("Bridge closed")]
	BridgeClosed,
}
