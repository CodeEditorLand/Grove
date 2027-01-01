//! # VSCode::LanguageSurface::LanguageNamespace::Methods::Languages::GetLanguagesAsync: Fetch the language identifiers from Mountain and cache them
//!
//! ## Contract
//!
//! - Fetch the language identifiers from Mountain and cache them.
//!
//! ## Limits
//!
//! - See the item contract below for details.

impl LanguageSurfaceLanguageNamespace {

	/// Fetch the language identifiers from Mountain and cache them.
	pub async fn GetLanguagesAsync(&self) -> Vec<String> {
		let Some(Transport) = &self.transport else {
			return self.GetLanguages();
		};

		let msg = serde_json::json!({
			"method": "languages:getLanguages",
			"parameters": {},
		});

		let Ok(bytes) = serde_json::to_vec(&msg) else {
			return self.GetLanguages();
		};

		match Transport.send(&bytes).await {
			Ok(response) => {
				match serde_json::from_slice::<Vec<String>>(&response) {
					Ok(Languages) => {
						self.PrimeLanguages(Languages.clone());

						Languages
					},

					Err(e) => {
						dev_log!(
							"extensions",

							"[GetLanguagesAsync] parse error: {}",

							e
						);

						self.GetLanguages()
					},
				}
			},

			Err(e) => {
				dev_log!("extensions", "[GetLanguagesAsync] error: {}", e);

				self.GetLanguages()
			},
		}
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
