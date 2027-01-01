//! # Transport::Channel::WASMTransport::Contract::WASMTransportError: transport errors
//!
//! ## Contract
//!
//! - `ContractWASMTransportError`: module-not-found, function-not-found, not-connected, compilation
//!   and timeout failures.
//!
//! ## Limits
//!
//! - Display strings come from the `thiserror` attributes only.

/// WASM transport errors
#[derive(Debug, thiserror::Error)]
pub enum ContractWASMTransportError {

	/// Module not found error
	#[error("Module not found: {0}")]
	ModuleNotFound(String),

	/// Function not found error
	#[error("Function not found: {0}")]
	FunctionNotFound(String),

	/// Function call failed error
	#[error("Function call failed: {0}")]
	FunctionCallFailed(String),

	/// Memory error
	#[error("Memory error: {0}")]
	MemoryError(String),

	/// Runtime error
	#[error("Runtime error: {0}")]
	RuntimeError(String),

	/// Invalid request error
	#[error("Invalid request: {0}")]
	InvalidRequest(String),

	/// Not connected error
	#[error("Not connected")]
	NotConnected,

	/// Compilation failed error
	#[error("Compilation failed: {0}")]
	CompilationFailed(String),

	/// Timeout error
	#[error("Timeout")]
	Timeout,
}
