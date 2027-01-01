//! # VSCode::LanguageSurface::LanguageNamespace::Test: LanguageNamespace tests
//!
//! ## Contract
//!
//! - Covers selector matching scores, the primed language cache, on-type
//!   formatting trigger storage and the Mountain provider wire mapping.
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

		let Selector: DocumentSelector = vec![DocumentFilter {
			language: Some("rust".to_string()),

			scheme: Some("file".to_string()),

			pattern: None,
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

	/// On-type formatting keeps every trigger character it was registered
	/// with instead of dropping the argument.
	#[test]
	fn OnTypeFormattingStoresTriggerCharacters() {
		let Namespace = LanguageNamespace::new();

		let _Disposable = Namespace.RegisterOnTypeFormattingEditProvider(
			{
				let Eliminated: DocumentSelector = vec![DocumentFilter {
					language: Some("rust".to_string()),

					scheme: None,

					pattern: None,
				}];

				Eliminated
			},
			vec!["}".to_string(), ";".to_string()],
		);

		let Record = Namespace
			.store
			.entries
			.get_cloned(&0u64)
			.expect("on-type formatting registration record");

		assert_eq!(Record.0, "onTypeFormatting");

		assert_eq!(Record.1, "rust");

		assert_eq!(Record.2, "},;");
	}

	/// Provider types map to the snake-case `register_*_provider` wires
	/// Mountain accepts; unknown types keep the legacy spelling fallback.
	#[test]
	fn ProviderWireMapsToMountainRegistrationNames() {
		assert_eq!(Provider_Wire::Fn("hover"), Some("hover_provider"));

		assert_eq!(
			Provider_Wire::Fn("completion"),
			Some("completion_item_provider")
		);

		assert_eq!(
			Provider_Wire::Fn("onTypeFormatting"),
			Some("on_type_formatting_provider")
		);

		assert_eq!(Provider_Wire::Fn("references"), Some("reference_provider"));

		assert_eq!(
			Provider_Wire::Fn("workspaceSymbol"),
			Some("work_space_symbol_provider")
		);

		assert_eq!(Provider_Wire::Fn("languageConfiguration"), None);
	}

	use crate::API::VSCode::{
		Contract::{
			DocumentFilter::ContractDocumentFilter as DocumentFilter,
			DocumentSelector::ContractDocumentSelector as DocumentSelector,
		},
		LanguageSurface::LanguageNamespace::{
			LanguageSurfaceLanguageNamespace as LanguageNamespace,
			Methods::Registration::Provider_Wire,
		},
	};
}
