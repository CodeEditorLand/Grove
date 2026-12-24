//! # VSCode::LanguageSurface::LanguageNamespace::Test: LanguageNamespace tests
//!
//! ## Contract
//!
//! - Covers selector matching scores and the primed language cache.
//! - `MUST NOT` ship: the module compiles only under `#[cfg(test)]`.
//!
//! ## Limits
//!
//! - No test here talks to a live Mountain host.

#[cfg(test)]
mod Test {

	/// A language + scheme filter scores 10 for a matching document and 0 for
	/// a mismatched language or scheme.
	#[test]
	fn MatchScoresLanguageAndScheme() {
		let Namespace = LanguageNamespace::new();

		let Selector:DocumentSelector = vec![DocumentFilter {
			language:Some("rust".to_string()),

			scheme:Some("file".to_string()),

			pattern:None,
		}];

		assert_eq!(
			Namespace.Match(&Selector, "file:///tmp/main.rs", "rust"),
			10
		);

		assert_eq!(
			Namespace.Match(&Selector, "file:///tmp/main.rs", "python"),
			0
		);

		assert_eq!(
			Namespace.Match(&Selector, "untitled:Untitled-1", "rust"),
			0
		);
	}

	/// Primed languages are returned by the synchronous accessor.
	#[test]
	fn PrimeLanguagesFillsCache() {
		let Namespace = LanguageNamespace::new();

		Namespace.PrimeLanguages(vec!["rust".to_string(), "water".to_string()]);

		assert_eq!(
			Namespace.GetLanguages(),
			vec!["rust".to_string(), "water".to_string()]
		);
	}

	use crate::API::VSCode::Contract::DocumentFilter::Struct as DocumentFilter;
	use crate::API::VSCode::Contract::DocumentSelector::Type as DocumentSelector;
	use crate::API::VSCode::LanguageSurface::LanguageNamespace::Struct as LanguageNamespace;
}
