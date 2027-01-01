//! # VSCode::LanguageSurface::LanguageNamespace::Methods::Languages::Match: Score `selector` against `uri` and `language`; 0 means no match
//!
//! ## Contract
//!
//! - Score `selector` against `uri` and `language`; 0 means no match.
//!
//! ## Limits
//!
//! - See the item contract below for details.

impl LanguageSurfaceLanguageNamespace {
	/// Score `selector` against `uri` and `language`; 0 means no match.
	pub fn Match(
		&self,

		selector: &DocumentSelector,

		uri: &str,

		language: &str,
	) -> u32 {
		let Scheme = uri.split(':').next().unwrap_or("");

		let mut Best = 0u32;

		for Filter in selector {
			if !(match &Filter.language {
				Some(Expected) => Expected.as_str() == language,

				None => true,
			}) {
				continue;
			}

			if !(match &Filter.scheme {
				Some(Expected) => Expected.as_str() == Scheme,

				None => true,
			}) {
				continue;
			}

			if !(match &Filter.pattern {
				Some(Pattern) => Self::GlobMatch(Pattern, uri),

				None => true,
			}) {
				continue;
			}

			let Score = if Filter.language.is_some() {
				10
			} else if Filter.scheme.is_some() {
				5
			} else if Filter.pattern.is_some() {
				1
			} else {
				10
			};

			if Score > Best {
				Best = Score;
			}
		}

		Best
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
