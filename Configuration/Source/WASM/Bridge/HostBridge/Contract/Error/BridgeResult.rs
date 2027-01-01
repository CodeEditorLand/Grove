//! # WASM::Bridge::HostBridge::Contract::Error::BridgeResult: bridge result alias
//!
//! ## Contract
//!
//! - `Type<<T>>`: alias for `Result<T, BridgeError>`.
//!
//! ## Limits
//!
//! - Alias only; `BridgeError::ErrorBridgeError` owns the variants.

/// Type-safe result for operations
pub type ErrorBridgeResult<T> = Result<T, BridgeError>;

use super::BridgeError::ErrorBridgeError as BridgeError;
