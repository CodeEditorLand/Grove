//! # VSCode::Registration: one registration in a VSCode API namespace
//!
//! ## Contract
//!
//! - `Register(Store, Transport, Kind, ID, Label, Register_Method,
//!   Dispose_Method, Namespace, Registered, Disposed) -> Disposable`: inserts a
//!   registration under `Kind`, logs `<Namespace> <Registered>`, forwards
//!   `Register_Method` with `{extension_id, handle, id, label}` when a
//!   transport is wired, and returns a `Disposable` that removes it, logs
//!   `<Namespace> <Disposed>` and forwards `Dispose_Method` with
//!   `{extension_id, handle}`.
//! - `Register_Type(Store, Transport, Kind, Type, Register_Method,
//!   Dispose_Method, Namespace, Registered, Disposed) -> Disposable`: the same
//!   for a type-only registration, forwarding `{extension_id, handle, type}`
//!   and logging `type=<Type>`.
//! - `MUST NOT` block the caller on the transport: notification sends are
//!   spawned and never awaited (mechanism: `tokio::spawn`).
//! - Serialization failures for forwarded notifications are discarded.
//!
//! ## Limits
//!
//! - Sends only the selector strings, never the registered object.
//! - Does not track state; the caller's `ProviderStore` owns the registrations.
//!
//! Because: the VSCode namespaces repeated the same insert, notify and dispose
//! body; one owner keeps the forwarding and disposal in step.

use std::sync::Arc;

use serde_json;

use super::{Disposable::Disposable, ProviderStore::ProviderStore};

use crate::{Transport::Strategy::Transport, dev_log};

/// Insert a registration, forward its creation and return its disposer.
pub fn Register(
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

	Register_Inner(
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

/// Insert a type-only registration, forward its creation and return its
/// disposer.
pub fn Register_Type(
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

	Register_Inner(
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

/// Insert one registration, log it, forward its creation and return its
/// disposer; `Payload` builds the registration parameters.
fn Register_Inner(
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
		Send(Transport, Register_Method, Payload(Handle, Selector, Trigger));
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
			Send(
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

/// Send one notification without blocking the caller.
fn Send(Transport:&Arc<Transport>, Method:&str, Parameters:serde_json::Value) {

	let Notification =
		serde_json::json!({ "method": Method, "parameters": Parameters });

	if let Ok(Bytes) = serde_json::to_vec(&Notification) {
		let TransportClone = Arc::clone(Transport);

		if let Ok(Runtime) = tokio::runtime::Handle::try_current() {
			Runtime.spawn(async move {
				let _ = TransportClone.SendNoResponse(&Bytes).await;
			});
		}
	}
}
