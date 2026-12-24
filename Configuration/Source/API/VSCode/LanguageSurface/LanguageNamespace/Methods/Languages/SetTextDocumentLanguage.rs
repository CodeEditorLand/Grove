//! # VSCode::LanguageSurface::LanguageNamespace::Methods::Languages::SetTextDocumentLanguage: Set the language of a text document
//!
//! ## Contract
//!
//! - Set the language of a text document.
//!
//! ## Limits
//!
//! - See the item contract below for details.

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

impl Struct {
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

		if let Ok(Runtime) = tokio::runtime::Handle::try_current() {
			Runtime.spawn(async move {
				let _ = TransportClone.SendNoResponse(&Bytes).await;
			});
		}

		Ok(())
	}
}
