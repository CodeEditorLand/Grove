//! # VSCode::Contract::Registration::Register_Type: register a type-only item
//!
//! ## Contract
//!
//! - `Fn(Store, Transport, Kind, Type, Register_Method, Dispose_Method,
//!   Namespace, Registered, Disposed) -> Disposable`: inserts a type-only
//!   registration, forwards `{extension_id, handle, type}` and logs
//!   `type=<Type>`.
//!
//! ## Limits
//!
//! - Sends only the selector strings, never the registered object.

/// Insert a type-only registration, forward its creation and return its
/// disposer.
pub fn Fn(
	Store:&Arc<ProviderStore>,

	Transport:&Option<Arc<Transport>>,

	Kind:&str,

	Type:&str,

	Register_Method:&str,

	Dispose_Method:&'static str,

	Namespace:&'static str,

	Registered:&str,

	Disposed:&'static str,
) -> Disposable {

	super::Register_Inner::Fn(
		Store,

		Transport,

		Kind,

		Type,

		"",

		"type",

		Register_Method,

		Dispose_Method,

		Namespace,

		Registered,

		Disposed,

		|Handle, Type, _Label| {
			serde_json::json!({
				"extension_id": "grove-extension",
				"handle": Handle,
				"type": Type,
			})
		},
	)
}

use std::sync::Arc;

use crate::{
	API::VSCode::Contract::{
		Disposable::ContractDisposable as Disposable,
		ProviderStore::ContractProviderStore as ProviderStore,
	},
	Transport::Strategy::Transport::StrategyTransport as Transport,
};
