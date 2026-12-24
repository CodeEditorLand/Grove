//! # WASM::Bridge::HostBridge::Contract::Error::BridgeResult: bridge result alias
//!
//! ## Contract
//!
//! - `Type<<T>>`: alias for `Result<T, BridgeError>`.
//!
//! ## Limits
//!
//! - Alias only; `BridgeError::Enum` owns the variants.

use super::BridgeError::Enum as BridgeError;

/// Type-safe result for operations
pub type Type<T> = Result<T, BridgeError>;
