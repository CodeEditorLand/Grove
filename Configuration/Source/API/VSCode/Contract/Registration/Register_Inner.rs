//! # VSCode::Contract::Registration::Register_Inner: insert one registration
//!
//! ## Contract
//!
//! - `Fn(Store, Transport, Kind, Selector, Trigger, Field, Register_Method,
//!   Dispose_Method, Namespace, Registered, Disposed, Payload) -> Disposable`:
//!   inserts one registration, logs it, forwards its creation and returns its
//!   disposer; `Payload` builds the registration parameters.
//!
//! ## Limits
//!
//! - Internal helper for `Register::Fn` and `Register_Type::Fn`.

/// Insert one registration, log it, forward its creation and return its
/// disposer; `Payload` builds the registration parameters.
pub(super) fn Fn(
	Store:&Arc<ProviderStore>,

	Transport:&Option<Arc<Transport>>,

	Kind:&str,

	Selector:&str,

	Trigger:&str,

	Field:&str,

	Register_Method:&str,

	Dispose_Method:&'static str,

	Namespace:&'static str,

	Registered:&str,

	Disposed:&'static str,

	Payload:fn(u32, &str, &str) -> serde_json::Value,
) -> Disposable {

	let Handle = Store.insert_with_trigger(Kind, Selector, Trigger);

	dev_log!(
		"extensions",

		"[{}] {} handle={} {}={}",

		Namespace,

		Registered,

		Handle,

		Field,

		Selector
	);

	if let Some(Transport) = Transport {
		super::Send::Fn(
			Transport,

			Register_Method,

			Payload(Handle, Selector, Trigger),
		);
	}

	let Store = Arc::clone(Store);

	let TransportForDispose = Transport.as_ref().map(Arc::clone);

	Disposable::WithCallback(Box::new(move || {
		Store.remove(Handle);

		dev_log!(
			"extensions",

			"[{}] {} handle={}",

			Namespace,

			Disposed,

			Handle
		);

		if let Some(Transport) = &TransportForDispose {
			super::Send::Fn(
				Transport,

				Dispose_Method,

				serde_json::json!({
					"extension_id": "grove-extension",
					"handle": Handle,
				}),
			);
		}
	}))
}

use std::sync::Arc;

use crate::{
	API::VSCode::Contract::{
		Disposable::ContractDisposable as Disposable,
		ProviderStore::ContractProviderStore as ProviderStore,
	},
	Transport::Strategy::Transport::StrategyTransport as Transport,
	dev_log,
};
