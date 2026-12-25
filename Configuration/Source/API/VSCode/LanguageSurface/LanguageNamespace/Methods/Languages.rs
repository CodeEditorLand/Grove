//! # VSCode::LanguageSurface::LanguageNamespace::Methods::Languages: Languages methods
//!
//! ## Contract
//!
//! - Declares the children `GetLanguages`, `GetLanguagesAsync`, `GlobMatch`,
//!   `Match`, `PrimeLanguages`, `SetTextDocumentLanguage`; each leaf holds one
//!   single-method `impl Struct`.
//! - `MUST NOT` define a method in this file; each child owns one.
//!
//! ## Limits
//!
//! - Nothing at this level: declaration file; each category owns its methods.

pub mod GetLanguages;

pub mod GetLanguagesAsync;

pub mod GlobMatch;

pub mod Match;

pub mod PrimeLanguages;

pub mod SetTextDocumentLanguage;
