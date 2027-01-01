//! # Host::Runtime::APIBridge::APIBridgeImpl::Default: Default delegates to new
//!
//! ## Contract
//!
//! - Default delegates to new.
//!
//! ## Limits
//!
//! - See the item contract below for details.

impl Default for APIBridgeAPIBridgeImpl {

	fn default() -> Self { Self::new() }
}

use super::APIBridgeAPIBridgeImpl;
