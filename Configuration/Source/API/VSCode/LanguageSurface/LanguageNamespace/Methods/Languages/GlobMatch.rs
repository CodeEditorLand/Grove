//! # VSCode::LanguageSurface::LanguageNamespace::Methods::Languages::GlobMatch: Match a `*`/`?` glob pattern against a path
//!
//! ## Contract
//!
//! - Match a `*`/`?` glob pattern against a path.
//!
//! ## Limits
//!
//! - See the item contract below for details.

impl Struct {
	/// Match a `*`/`?` glob pattern against a path.
	pub(in crate::API::VSCode::LanguageSurface::LanguageNamespace) fn GlobMatch(pattern:&str, path:&str) -> bool {
		let Pattern:Vec<char> = pattern.chars().collect();

		let Path:Vec<char> = path.chars().collect();

		let mut P = 0usize;

		let mut T = 0usize;

		let mut Star:Option<usize> = None;

		let mut Match = 0usize;

		while T < Path.len() {
			if P < Pattern.len() && (Pattern[P] == '?' || Pattern[P] == Path[T])
			{
				P += 1;

				T += 1;
			} else if P < Pattern.len() && Pattern[P] == '*' {
				Star = Some(P);

				Match = T;

				P += 1;
			} else if let Some(StarIndex) = Star {
				P = StarIndex + 1;

				Match += 1;

				T = Match;
			} else {
				return false;
			}
		}

		while P < Pattern.len() && Pattern[P] == '*' {
			P += 1;
		}

		P == Pattern.len()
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
