//! # VSCode::Contract::Registration::Register: register a keyed item
//!
//! ## Contract
//!
//! - `Fn(Store, Transport, Kind, ID, Label, Register_Method, Dispose_Method,
//!   Namespace, Registered, Disposed) -> Disposable`: inserts a registration
//!   under `Kind`, logs `<Namespace> <Registered>`, forwards `Register_Method`
//!   with `{extension_id, handle, id, label}` when a transport is wired, and
//!   returns a `Disposable` that removes it, logs `<Namespace> <Disposed>` and
//!   forwards `Dispose_Method` with `{extension_id, handle}`.
//!
//! ## Limits
//!
//! - Sends only the selector strings, never the registered object.

/// Insert a registration, forward its creation and return its disposer.
pub fn Fn(
	Store:&Arc<ProviderStore>,

	Transport:&Option<Arc<Transport>>,

	Kind:&str,

	ID:&str,

	Label:&str,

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

		ID,

		Label,

		"id",

		Register_Method,

		Dispose_Method,

		Namespace,

		Registered,

		Disposed,

		|Handle, ID, Label| {
			serde_json::json!({
				"extension_id": "grove-extension",
				"handle": Handle,
				"id": ID,
				"label": Label,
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
