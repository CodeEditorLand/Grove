//! # Host::Extension::ExtensionHost::Drop: drop logging
//!
//! ## Contract
//!
//! - `Drop` logs that the host was dropped.
//!
//! ## Limits
//!
//! - Does not shut the host down.

impl Drop for ExtensionExtensionHost {

	fn drop(&mut self) {
		dev_log!("lifecycle", "ExtensionHost dropped");
	}
}

use super::ExtensionExtensionHost;

use crate::dev_log;
