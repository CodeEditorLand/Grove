//! # VSCode::LanguageSurface::LanguageNamespace::Methods::Languages::Match: Score `selector` against `uri` and `language`; 0 means no match
//!
//! ## Contract
//!
//! - Score `selector` against `uri` and `language`; 0 means no match.
//!
//! ## Limits
//!
//! - See the item contract below for details.

impl Struct {
	/// Score `selector` against `uri` and `language`; 0 means no match.
	pub fn Match(
		&self,

		selector:&DocumentSelector,

		uri:&str,

		language:&str,
	) -> u32 {
		let Scheme = uri.split(':').next().unwrap_or("");

		let mut Best = 0u32;

		for Filter in selector {
			let LanguageMatch = match &Filter.language {
				Some(Expected) => Expected.as_str() == language,

				None => true,
			};

			if !LanguageMatch {
				continue;
			}

			let SchemeMatch = match &Filter.scheme {
				Some(Expected) => Expected.as_str() == Scheme,

				None => true,
			};

			if !SchemeMatch {
				continue;
			}

			let PatternMatch = match &Filter.pattern {
				Some(Pattern) => Self::GlobMatch(Pattern, uri),

				None => true,
			};

			if !PatternMatch {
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
