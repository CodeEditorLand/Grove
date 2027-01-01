//! # VSCode::Contract::Disposable::Default: a no-op handle
//!
//! ## Contract
//!
//! - `Default::default() -> Struct`: returns `Struct::new()`.
//!
//! ## Limits
//!
//! - Delegates to `New::Struct::new`.

impl Default for ContractDisposable {

	fn default() -> Self { Self::new() }
}

use super::ContractDisposable;
