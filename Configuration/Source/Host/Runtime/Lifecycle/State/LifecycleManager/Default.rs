//! # Host::Runtime::Lifecycle::State::LifecycleManager::Default: default manager
//!
//! ## Contract
//!
//! - `Default` delegates to `Struct::new`.
//!
//! ## Limits
//!
//! - Same as `new`.

use super::Struct;

impl Default for Struct {
	fn default() -> Self { Self::new() }
}
