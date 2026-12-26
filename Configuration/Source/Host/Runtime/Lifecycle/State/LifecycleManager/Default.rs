//! # Host::Runtime::Lifecycle::State::LifecycleManager::Default: default manager
//!
//! ## Contract
//!
//! - `Default` delegates to `Struct::new`.
//!
//! ## Limits
//!
//! - Same as `new`.

impl Default for Struct {

	fn default() -> Self { Self::new() }
}

use super::Struct;
