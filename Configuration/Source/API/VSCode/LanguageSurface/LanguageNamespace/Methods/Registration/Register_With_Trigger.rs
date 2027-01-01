//! # VSCode::LanguageSurface::LanguageNamespace::Methods::Registration::Register_With_Trigger: Internal helper: insert a registration (optionally with trigger characters) and return a disposable handle
//!
//! ## Contract
//!
//! - Internal helper: insert a registration (optionally with trigger
//!   characters) and return a disposable handle.
//! - Forwards the serialized document selector (not only its language ids), the
//!   trigger-character array as both `triggerCharacters` and
//!   `options.triggerCharacters`, and the comma-joined `trigger_characters`
//!   string Mountain's registration handlers read.
//! - Maps the camelCase provider type to Mountain's snake-case
//!   `register_*_provider` / `unregister_*_provider` wire names.
//!
//! ## Limits
//!
//! - See the item contract below for details.

impl LanguageSurfaceLanguageNamespace {

	/// Internal helper: insert a registration (optionally with trigger
	/// characters) and return a disposable handle.
	pub(in crate::API::VSCode::LanguageSurface::LanguageNamespace) fn register_with_trigger(
		&self,

		provider_type:&str,

		selector:&DocumentSelector,

		trigger_characters:Option<&[String]>,
	) -> Disposable {
		let ProviderTypeOwned = provider_type.to_string();

		let SelectorStr = selector
			.iter()
			.filter_map(|F| F.language.as_deref())
			.collect::<Vec<_>>()
			.join(",");

		let SelectorValue:Vec<serde_json::Value> = selector
			.iter()
			.map(|Filter| {
				let mut Object = serde_json::Map::new();

				if let Some(Language) = &Filter.language {
					let _ = Object.insert(
						"language".to_string(),

						serde_json::json!(Language),
					);
				}

				if let Some(Scheme) = &Filter.scheme {
					let _ = Object.insert(
						"scheme".to_string(),

						serde_json::json!(Scheme),
					);
				}

				if let Some(Pattern) = &Filter.pattern {
					let _ = Object.insert(
						"pattern".to_string(),

						serde_json::json!(Pattern),
					);
				}

				serde_json::Value::Object(Object)
			})
			.collect();

		let TriggerChars:Vec<String> = trigger_characters
			.map(|Characters| Characters.to_vec())
			.unwrap_or_default();

		let TriggerStr = TriggerChars.join(",");

		let (RegisterMethod, UnregisterMethod) =
			match super::Provider_Wire::Fn(&ProviderTypeOwned) {
				Some(Wire) => {
					(
						format!("register_{}", Wire),

						format!("unregister_{}", Wire),
					)
				},

				None => {
					(
						format!("register_{}", ProviderTypeOwned),

						format!("unregister_{}", ProviderTypeOwned),
					)
				},
			};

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
					"method": RegisterMethod,
					"parameters": {
						"extension_id": "grove-extension",
						"handle": Handle,
						"language_selector": SelectorValue,
						"languages": SelectorStr,
						"options": { "triggerCharacters": TriggerChars.clone() },
						"triggerCharacters": TriggerChars.clone(),
						"trigger_characters": TriggerStr,
					}
				});

				match serde_json::to_vec(&Notification) {
					Ok(Bytes) => {
						let TransportClone = Arc::clone(Transport);

						let _ = Hosted::Execution::Spawn::Owned(
							Hosted::Execution::Lane::ExecutionLane::Background,

							async move {
								let _ = TransportClone.SendNoResponse(&Bytes).await;
							},
						)
						.expect("Grove task requires a Tokio runtime");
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
					"method": UnregisterMethod,
					"parameters": {
						"extension_id": "grove-extension",
						"handle": Handle,
					}
				});

				if let Ok(Bytes) = serde_json::to_vec(&Notification) {
					let TransportClone = Arc::clone(Transport);

					let _ = Hosted::Execution::Spawn::Owned(
						Hosted::Execution::Lane::ExecutionLane::Background,

						async move {
							let _ = TransportClone.SendNoResponse(&Bytes).await;
						},
					);
				}
			}
		}))
	}
}

use std::sync::{Arc, RwLock};

use serde_json;

use crate::{
	API::VSCode::{
		CommandSurface::DiagnosticCollection::CommandSurfaceDiagnosticCollection as DiagnosticCollection,
		Contract::{
			Disposable::ContractDisposable as Disposable,
			DocumentFilter::ContractDocumentFilter as DocumentFilter,
			DocumentSelector::ContractDocumentSelector as DocumentSelector,
			ProviderStore::ContractProviderStore as ProviderStore,
			Registration,
		},
		LanguageSurface::{
			CompletionItemProvider::CompletionItemProvider::CompletionItemProviderCompletionItemProvider as CompletionItemProvider,
			LanguageNamespace::LanguageSurfaceLanguageNamespace,
		},
	},
	Transport::Strategy::Transport::StrategyTransport as Transport,
	dev_log,
};
