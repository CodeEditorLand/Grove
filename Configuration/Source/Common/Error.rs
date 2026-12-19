//! # Common::Error: Grove error types
//!
//! ## What this is
//!
//! The unified Grove error type `GroveError` (serializable) covering
//! extension not-found/load-failed/activation-failed and the remaining
//! categories, with the `GroveResult<T>` alias.
//!
//! ## What it refuses
//!
//! - Nothing at this level: it is the error type itself; each variant carries
//!   its own message.

use std::fmt;

/// Grove result type alias
pub type GroveResult<T> = Result<T, GroveError>;

/// Grove error type
#[derive(Debug, Clone, serde::Serialize, serde::Deserialize)]
pub enum GroveError {
	/// Extension not found error
	ExtensionNotFound {
		/// The extension identifier
		extension_id:String,

		/// Optional error message
		message:Option<String>,
	},

	/// Extension loading failed error
	ExtensionLoadFailed {
		/// The extension identifier
		extension_id:String,

		/// The failure reason
		reason:String,

		/// Optional path to the extension
		path:Option<String>,
	},

	/// Extension activation failed error
	ActivationFailed {
		/// The extension identifier
		extension_id:String,

		/// The failure reason
		reason:String,
	},

	/// Extension deactivation failed error
	DeactivationFailed {
		/// The extension identifier
		extension_id:String,

		/// The failure reason
		reason:String,
	},

	/// WASM runtime error
	WASMRuntimeError {
		/// The error reason
		reason:String,

		/// Optional module identifier
		module_id:Option<String>,
	},

	/// WASM compilation failed error
	WASMCompilationFailed {
		/// The failure reason
		reason:String,

		/// Optional path to the module
		module_path:Option<String>,
	},

	/// WASM module not found error
	WASMModuleNotFound {
		/// The module identifier
		module_id:String,
	},

	/// Transport error
	TransportError {
		/// The transport type
		transport_type:String,

		/// The error reason
		reason:String,
	},

	/// Connection error
	ConnectionError {
		/// The endpoint that failed
		endpoint:String,

		/// The error reason
		reason:String,
	},

	/// API call error
	APIError {
		/// The API method that failed
		api_method:String,

		/// The error reason
		reason:String,

		/// Optional error code
		error_code:Option<i32>,
	},

	/// Configuration error
	ConfigurationError {
		/// The configuration key
		key:String,

		/// The error reason
		reason:String,
	},

	/// I/O error
	IOError {
		/// Optional path related to the error
		path:Option<String>,

		/// The operation that failed
		operation:String,

		/// The error reason
		reason:String,
	},

	/// Serialization error
	SerializationError {
		/// The type name being serialized
		type_name:String,

		/// The error reason
		reason:String,
	},

	/// Deserialization error
	DeserializationError {
		/// The type name being deserialized
		type_name:String,

		/// The error reason
		reason:String,
	},

	/// Timeout error
	Timeout {
		/// The operation that timed out
		operation:String,

		/// The timeout duration in milliseconds
		timeout_ms:u64,
	},

	/// Invalid argument error
	InvalidArgument {
		/// The argument name
		argument_name:String,

		/// The error reason
		reason:String,
	},

	/// Not implemented error
	NotImplemented {
		/// The feature that is not implemented
		feature:String,
	},

	/// Permission denied error
	PermissionDenied {
		/// The resource that was denied
		resource:String,

		/// The error reason
		reason:String,
	},

	/// Resource exhausted error
	ResourceExhausted {
		/// The resource that was exhausted
		resource:String,

		/// The error reason
		reason:String,
	},

	/// Internal error
	InternalError {
		/// The error reason
		reason:String,

		/// Optional backtrace (skipped during serialization)
		#[serde(skip)]
		backtrace:Option<String>,
	},
}

// Get error code for categorization
Connective::Names! {
	Enum: GroveError,

	Get: error_code,

	Rows: {
		ExtensionNotFound => "EXT_NOT_FOUND",

		ExtensionLoadFailed => "EXT_LOAD_FAILED",

		ActivationFailed => "ACTIVATION_FAILED",

		DeactivationFailed => "DEACTIVATION_FAILED",

		WASMRuntimeError => "WASM_RUNTIME_ERROR",

		WASMCompilationFailed => "WASM_COMPILATION_FAILED",

		WASMModuleNotFound => "WASM_MODULE_NOT_FOUND",

		TransportError => "TRANSPORT_ERROR",

		ConnectionError => "CONNECTION_ERROR",

		APIError => "API_ERROR",

		ConfigurationError => "CONFIGURATION_ERROR",

		IOError => "IO_ERROR",

		SerializationError => "SERIALIZATION_ERROR",

		DeserializationError => "DESERIALIZATION_ERROR",

		Timeout => "TIMEOUT",

		InvalidArgument => "INVALID_ARGUMENT",

		NotImplemented => "NOT_IMPLEMENTED",

		PermissionDenied => "PERMISSION_DENIED",

		ResourceExhausted => "RESOURCE_EXHAUSTED",

		InternalError => "INTERNAL_ERROR",
	},
}

impl GroveError {
	/// Create extension not found error
	pub fn CreateExtensionNotFound(extension_id:impl Into<String>) -> Self {
		Self::ExtensionNotFound {
			extension_id:extension_id.into(),

			message:None,
		}
	}

	/// Create extension load failed error
	pub fn CreateExtensionLoadFailed(
		extension_id:impl Into<String>,

		reason:impl Into<String>,
	) -> Self {
		Self::ExtensionLoadFailed {
			extension_id:extension_id.into(),

			path:None,

			reason:reason.into(),
		}
	}

	/// Create activation failed error
	pub fn CreateActivationFailed(
		extension_id:impl Into<String>,

		reason:impl Into<String>,
	) -> Self {
		Self::ActivationFailed {
			extension_id:extension_id.into(),

			reason:reason.into(),
		}
	}

	/// Create WASM runtime error
	pub fn CreateWASMRuntimeError(reason:impl Into<String>) -> Self {
		Self::WASMRuntimeError { module_id:None, reason:reason.into() }
	}

	/// Create transport error
	pub fn CreateTransportError(
		transport_type:impl Into<String>,

		reason:impl Into<String>,
	) -> Self {
		Self::TransportError {
			reason:reason.into(),

			transport_type:transport_type.into(),
		}
	}

	/// Create connection error
	pub fn CreateConnectionError(
		endpoint:impl Into<String>,

		reason:impl Into<String>,
	) -> Self {
		Self::ConnectionError { endpoint:endpoint.into(), reason:reason.into() }
	}

	/// Create API error
	pub fn CreateAPIError(
		api_method:impl Into<String>,

		reason:impl Into<String>,
	) -> Self {
		Self::APIError {
			api_method:api_method.into(),

			error_code:None,

			reason:reason.into(),
		}
	}

	/// Create timeout error
	pub fn timeout(operation:impl Into<String>, timeout_ms:u64) -> Self {
		Self::Timeout { operation:operation.into(), timeout_ms }
	}

	/// Create invalid argument error
	pub fn CreateInvalidArgument(
		argument_name:impl Into<String>,

		reason:impl Into<String>,
	) -> Self {
		Self::InvalidArgument {
			argument_name:argument_name.into(),

			reason:reason.into(),
		}
	}

	/// Create not implemented error
	pub fn CreateNotImplemented(feature:impl Into<String>) -> Self {
		Self::NotImplemented { feature:feature.into() }
	}

	/// Check if error is recoverable
	pub fn IsRecoverable(&self) -> bool {
		matches!(
			self,
			Self::Timeout { .. }
				| Self::TransportError { .. }
				| Self::ConnectionError { .. }
				| Self::ResourceExhausted { .. }
		)
	}

	/// Check if error is transient (can be retried)
	pub fn IsTransient(&self) -> bool {
		matches!(
			self,
			Self::Timeout { .. }
				| Self::TransportError { .. }
				| Self::ConnectionError { .. }
		)
	}
}

impl fmt::Display for GroveError {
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

impl std::error::Error for GroveError {}

/// Convert from std::io::Error
impl From<std::io::Error> for GroveError {
	fn from(err:std::io::Error) -> Self {
		Self::IOError {
			operation:"unknown".to_string(),

			path:None,

			reason:err.to_string(),
		}
	}
}

/// Convert from serde_json::Error
impl From<serde_json::Error> for GroveError {
	fn from(err:serde_json::Error) -> Self {
		if err.is_io() {
			Self::IOError {
				operation:"serde_json".to_string(),

				path:None,

				reason:err.to_string(),
			}
		} else {
			Self::DeserializationError {
				reason:err.to_string(),

				type_name:"unknown".to_string(),
			}
		}
	}
}

/// Result extension trait for error handling
pub trait ResultExt<T> {
	/// Map error to GroveError
	fn MapGroveError(self, context:impl Into<String>) -> GroveResult<T>;
}

impl<T, E> ResultExt<T> for Result<T, E>
where
	E: std::error::Error + Send + Sync + 'static,
{
	fn MapGroveError(self, context:impl Into<String>) -> GroveResult<T> {
		self.map_err(|e| {
			GroveError::InternalError {
				backtrace:std::backtrace::Backtrace::capture()
					.to_string()
					.into(),
				reason:format!("{}: {}", context.into(), e),
			}
		})
	}
}

#[cfg(test)]
mod Test {
	use super::*;

	#[test]
	fn test_error_creation() {
		let err = GroveError::CreateExtensionNotFound("test.ext");

		assert_eq!(err.error_code(), "EXT_NOT_FOUND");
	}

	#[test]
	fn test_error_display() {
		let err = GroveError::CreateActivationFailed("test.ext", "timeout");

		assert!(err.to_string().contains("test.ext"));

		assert!(err.to_string().contains("timeout"));
	}

	#[test]
	fn test_error_retryable() {
		let timeout = GroveError::timeout("test", 5000);

		assert!(timeout.IsTransient());

		assert!(timeout.IsRecoverable());

		let not_found = GroveError::CreateExtensionNotFound("test.ext");

		assert!(!not_found.IsTransient());

		assert!(!not_found.IsRecoverable());
	}

	#[test]
	fn test_io_error_conversion() {
		let io_err =
			std::io::Error::new(std::io::ErrorKind::NotFound, "file not found");

		let grove_err = GroveError::from(io_err);

		assert_eq!(grove_err.error_code(), "IO_ERROR");
	}
}
