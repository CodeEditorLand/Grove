//! # VSCode::LanguageSurface::LanguageNamespace::Methods::Registration::Register_With_Trigger: Internal helper: insert a registration (optionally with trigger characters) and return a disposable handle
//!
//! ## Contract
//!
//! - Internal helper: insert a registration (optionally with trigger characters) and return a disposable handle.
//!
//! ## Limits
//!
//! - See the item contract below for details.

impl Struct {
	/// Internal helper: insert a registration (optionally with trigger
	/// characters) and return a disposable handle.
	pub(in crate::API::VSCode::LanguageSurface::LanguageNamespace) fn register_with_trigger(
		&self,

		provider_type:&str,

		selector:&DocumentSelector,

		trigger_characters:Option<&str>,
	) -> Disposable {
		let ProviderTypeOwned = provider_type.to_string();

		let SelectorStr = selector
			.iter()
			.filter_map(|F| F.language.as_deref())
			.collect::<Vec<_>>()
			.join(",");

		let TriggerStr = trigger_characters.unwrap_or("").to_string();

		let Handle = self.store.insert_with_trigger(
			&ProviderTypeOwned,
			&SelectorStr,
			&TriggerStr,
		);

		let Store = Arc::clone(&self.store);

		dev_log!(
			"extensions",
			"[LanguageNamespace] registered {} handle={} selector={} triggers={}",
			ProviderTypeOwned,
			Handle,
			SelectorStr,
			TriggerStr
		);

		// Forward registration to Mountain if transport is wired
		match &self.transport {
			Some(Transport) => {
				let Notification = serde_json::json!({
					"method": format!("register_{}", ProviderTypeOwned),
					"parameters": {
						"extension_id": "grove-extension",
						"handle": Handle,
						"language_selector": SelectorStr,
						"trigger_characters": TriggerStr,
					}
				});

				match serde_json::to_vec(&Notification) {
					Ok(Bytes) => {
						let TransportClone = Arc::clone(Transport);

						tokio::spawn(async move {
							let _ = TransportClone.SendNoResponse(&Bytes).await;
						});
					},

					Err(_) => {},
				}
			},

			None => {},
		}

		let TransportForDispose = self.transport.as_ref().map(Arc::clone);

		let DisposableType = ProviderTypeOwned.clone();

		Disposable::WithCallback(Box::new(move || {
			Store.remove(Handle);

			dev_log!(
				"extensions",
				"[LanguageNamespace] disposed {} handle={}",
				DisposableType,
				Handle
			);

			if let Some(Transport) = &TransportForDispose {
				let Notification = serde_json::json!({
					"method": format!("unregister_{}", DisposableType),
					"parameters": {
						"extension_id": "grove-extension",
						"handle": Handle,
					}
				});

				if let Ok(Bytes) = serde_json::to_vec(&Notification) {
					let TransportClone = Arc::clone(Transport);

					if let Ok(Runtime) = tokio::runtime::Handle::try_current() {
						Runtime.spawn(async move {
							let _ = TransportClone.SendNoResponse(&Bytes).await;
						});
					}
				}
			}
		}))
	}
}

use crate::API::VSCode::LanguageSurface::LanguageNamespace::Struct;

use std::sync::{Arc, RwLock};

use serde_json;

use crate::{
	API::VSCode::{
		Contract::DocumentFilter::Struct as DocumentFilter,
		LanguageSurface::CompletionItemProvider::CompletionItemProvider::Trait as CompletionItemProvider,
	},
	Transport::Strategy::Transport::Enum as Transport,
	dev_log,
};
use crate::API::VSCode::{
	CommandSurface::DiagnosticCollection::Struct as DiagnosticCollection,
	Contract::{
		Disposable::Struct as Disposable,
		DocumentSelector::Type as DocumentSelector,
		ProviderStore::Struct as ProviderStore,
		Registration,
	},
};
