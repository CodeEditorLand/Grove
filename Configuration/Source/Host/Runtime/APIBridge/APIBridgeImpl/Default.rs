//! # Host::Runtime::APIBridge::APIBridgeImpl::Default: Default delegates to new
//!
//! ## Contract
//!
//! - Default delegates to new.
//!
//! ## Limits
//!
//! - See the item contract below for details.

use super::Struct;

impl Default for Struct {
	fn default() -> Self { Self::new() }
}
