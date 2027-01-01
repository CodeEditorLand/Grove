//! # VSCode::LanguageSurface::LanguageNamespace::Methods::Languages::SetTextDocumentLanguage: Set the language of a text document
//!
//! ## Contract
//!
//! - Set the language of a text document.
//!
//! ## Limits
//!
//! - See the item contract below for details.

impl LanguageSurfaceLanguageNamespace {

	/// Set the language of a text document.
	pub fn SetTextDocumentLanguage(
		&self,

		uri:&str,

		language:&str,
	) -> Result<(), String> {
		let Some(Transport) = &self.transport else {
			return Err(
				"languages:setTextDocumentLanguage requires a transport"
					.to_string(),
			);
		};

		let Notification = serde_json::json!({
			"method": "languages:setTextDocumentLanguage",
			"parameters": { "language": language, "uri": uri },
		});

		let Bytes = serde_json::to_vec(&Notification).map_err(|e| {
			format!("languages:setTextDocumentLanguage serialise: {}", e)
		})?;

		let TransportClone = Arc::clone(Transport);

		let _ = Hosted::Execution::Spawn::Owned(
			Hosted::Execution::Lane::ExecutionLane::Background,

			async move {
				let _ = TransportClone.SendNoResponse(&Bytes).await;
			},
		);

		Ok(())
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
