//! # VSCode::LanguageSurface::LanguageNamespace::Methods::Providers::Symbols: Symbols methods
//!
//! ## Contract
//!
//! - Declares the children `RegisterDocumentHighlightProvider`,
//!   `RegisterDocumentSymbolProvider`, `RegisterFoldingRangeProvider`,
//!   `RegisterMultiDocumentHighlightProvider`,
//!   `RegisterNewSymbolNamesProvider`, `RegisterSelectionRangeProvider`,
//!   `RegisterStructuralDiffProvider`, `RegisterWorkspaceSymbolProvider`;
//!   each leaf holds one single-method `impl Struct`.
//! - `MUST NOT` define a method in this file; each child owns one.
//!
//! ## Limits
//!
//! - Nothing at this level: declaration file; each category owns its methods.

pub mod RegisterDocumentHighlightProvider;

pub mod RegisterDocumentSymbolProvider;

pub mod RegisterFoldingRangeProvider;

pub mod RegisterMultiDocumentHighlightProvider;

pub mod RegisterNewSymbolNamesProvider;

pub mod RegisterSelectionRangeProvider;

pub mod RegisterStructuralDiffProvider;

pub mod RegisterWorkspaceSymbolProvider;
