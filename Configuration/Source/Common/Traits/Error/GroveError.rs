//! # Common::Traits::Error::GroveError: trait-module error enum
//!
//! ## Contract
//!
//! - `ErrorGroveErrorEnumType`: thiserror error covering extension, activation, transport, WASM,
//!   API, configuration, I/O, serialization, timeout, argument and
//!   implementation failures.
//!
//! ## Limits
//!
//! - Display strings come from the `thiserror` attributes only.

/// Grove error type.
#[derive(Debug, thiserror::Error)]
pub enum ErrorGroveErrorEnumType {

	/// Extension not found.
	#[error("Extension not found: {0}")]
	ExtensionNotFound(String),

	/// Extension activation failed.
	#[error("Extension activation failed: {0}")]
	ActivationFailed(String),

	/// Extension deactivation failed.
	#[error("Extension deactivation failed: {0}")]
	DeactivationFailed(String),

	/// Transport error.
	#[error("Transport error: {0}")]
	TransportError(String),

	/// WASM runtime error.
	#[error("WASM runtime error: {0}")]
	WASMError(String),

	/// API error.
	#[error("API error: {0}")]
	APIError(String),

	/// Configuration error.
	#[error("Configuration error: {0}")]
	ConfigurationError(String),

	/// I/O error.
	#[error("I/O error: {0}")]
	IOError(#[from] std::io::Error),

	/// Serialization error.
	#[error("Serialization error: {0}")]
	SerializationError(String),

	/// Deserialization error.
	#[error("Deserialization error: {0}")]
	DeserializationError(String),

	/// Operation timed out.
	#[error("Operation timed out")]
	Timeout,

	/// Invalid argument.
	#[error("Invalid argument: {0}")]
	InvalidArgument(String),

	/// Not implemented.
	#[error("Not implemented: {0}")]
	NotImplemented(String),

	/// Generic error.
	#[error("{0}")]
	Other(String),
}

use std::fmt;
