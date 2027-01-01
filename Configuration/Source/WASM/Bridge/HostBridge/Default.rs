//! # WASM::Bridge::HostBridge::Default: default host bridge
//!
//! ## Contract
//!
//! - `Default` delegates to `Struct::new`.
//!
//! ## Limits
//!
//! - Same as `new`.

impl Default for BridgeHostBridge {

	fn default() -> Self { Self::new() }
}

use super::BridgeHostBridge;
