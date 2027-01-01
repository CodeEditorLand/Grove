//! # Common::Error::GroveError::Display: display formatting
//!
//! ## Contract
//!
//! - `Display` formats each `Enum` variant.
//!
//! ## Limits
//!
//! - Text only; no structured fields.

impl fmt::Display for ErrorGroveErrorEnum {

	fn fmt(&self, f:&mut fmt::Formatter<'_>) -> fmt::Result {
		match self {
			Self::ExtensionNotFound { extension_id, message } => {
				match message {
					Some(msg) => {
						write!(
							f,

							"Extension not found: {} - {}",

							extension_id, msg
						)
					},

					None => {
						write!(f, "Extension not found: {}", extension_id)
					},
				}
			},

			Self::ExtensionLoadFailed { extension_id, reason, path } => {
				match path {
					Some(path) => {
						write!(
							f,

							"Failed to load extension #{:?}: {} - {}",

							path, extension_id, reason
						)
					},

					None => {
						write!(
							f,

							"Failed to load extension {}: {}",

							extension_id, reason
						)
					},
				}
			},

			Self::ActivationFailed { extension_id, reason } => {
				write!(
					f,

					"Activation failed for extension {}: {}",

					extension_id, reason
				)
			},

			Self::DeactivationFailed { extension_id, reason } => {
				write!(
					f,

					"Deactivation failed for extension {}: {}",

					extension_id, reason
				)
			},

			Self::WASMRuntimeError { reason, module_id } => {
				match module_id {
					Some(id) => {
						write!(
							f,

							"WASM runtime error for module {}: {}",

							id, reason
						)
					},

					None => {
						write!(f, "WASM runtime error: {}", reason)
					},
				}
			},

			Self::WASMCompilationFailed { reason, module_path } => {
				match module_path {
					Some(path) => {
						write!(
							f,

							"WASM compilation failed for {:?}: {}",

							path, reason
						)
					},

					None => {
						write!(f, "WASM compilation failed: {}", reason)
					},
				}
			},

			Self::WASMModuleNotFound { module_id } => {
				write!(f, "WASM module not found: {}", module_id)
			},

			Self::TransportError { transport_type, reason } => {
				write!(f, "Transport error ({:?}): {}", transport_type, reason)
			},

			Self::ConnectionError { endpoint, reason } => {
				write!(f, "Connection error to {}: {}", endpoint, reason)
			},

			Self::APIError { api_method, reason, .. } => {
				write!(f, "API error for {}: {}", api_method, reason)
			},

			Self::ConfigurationError { key, reason } => {
				write!(f, "Configuration error for '{}': {}", key, reason)
			},

			Self::IOError { operation, reason, .. } => {
				write!(f, "I/O error for operation '{}': {}", operation, reason)
			},

			Self::SerializationError { type_name, reason } => {
				write!(
					f,

					"Serialization error for type '{}': {}",

					type_name, reason
				)
			},

			Self::DeserializationError { type_name, reason } => {
				write!(
					f,

					"Deserialization error for type '{}': {}",

					type_name, reason
				)
			},

			Self::Timeout { operation, timeout_ms } => {
				write!(
					f,

					"Timeout after {}ms for operation: {}",

					timeout_ms, operation
				)
			},

			Self::InvalidArgument { argument_name, reason } => {
				write!(f, "Invalid argument '{}': {}", argument_name, reason)
			},

			Self::NotImplemented { feature } => {
				write!(f, "Feature not implemented: {}", feature)
			},

			Self::PermissionDenied { resource, reason } => {
				write!(f, "Permission denied for '{}': {}", resource, reason)
			},

			Self::ResourceExhausted { resource, reason } => {
				write!(f, "Resource exhausted '{}': {}", resource, reason)
			},

			Self::InternalError { reason, .. } => {
				write!(f, "Internal error: {}", reason)
			},
		}
	}
}

use std::fmt;

use super::ErrorGroveErrorEnum;
