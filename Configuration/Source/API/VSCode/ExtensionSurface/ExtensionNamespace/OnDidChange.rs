//! # VSCode::ExtensionSurface::ExtensionNamespace::OnDidChange: subscribe to changes
//!
//! ## Contract
//!
//! - `Struct::OnDidChange() -> Disposable`: registers a change listener,
//!   forwards `extensions.onDidChange` when a transport is wired, and forwards
//!   `extensions.unregisterOnDidChange` on disposal.
//!
//! ## Limits
//!
//! - Forwards the subscription only; it does not deliver change events.

impl ExtensionSurfaceExtensionNamespace {

	/// Subscribe to extension changes; the returned `Disposable` unregisters
	/// the listener and forwards the unregistration when wired.
	pub fn OnDidChange(&self) -> Disposable {
		crate::API::VSCode::Contract::Registration::Register::Fn(
			&self.store,

			&self.transport,

			"extensions",

			"onDidChange",

			"",

			"extensions.onDidChange",

			"extensions.unregisterOnDidChange",

			"ExtensionNamespace",

			"registered extension change listener",

			"unregistered extension change listener",
		)
	}
}

use super::ExtensionSurfaceExtensionNamespace;

use crate::API::VSCode::Contract::Disposable::ContractDisposable as Disposable;
