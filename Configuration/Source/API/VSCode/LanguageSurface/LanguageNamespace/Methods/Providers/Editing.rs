//! # VSCode::LanguageSurface::LanguageNamespace::Methods::Providers::Editing: Editing methods
//!
//! ## Contract
//!
//! - Declares the children `RegisterColorProvider`,
//!   `RegisterDocumentDropEditProvider`,
//!   `RegisterDocumentFormattingEditProvider`, `RegisterDocumentLinkProvider`,
//!   `RegisterDocumentPasteEditProvider`,
//!   `RegisterDocumentRangeFormattingEditProvider`,
//!   `RegisterOnTypeFormattingEditProvider`; each leaf holds one single-method
//!   `impl Struct`.
//! - `MUST NOT` define a method in this file; each child owns one.
//!
//! ## Limits
//!
//! - Nothing at this level: declaration file; each category owns its methods.

pub mod RegisterColorProvider;

pub mod RegisterDocumentDropEditProvider;

pub mod RegisterDocumentFormattingEditProvider;

pub mod RegisterDocumentLinkProvider;

pub mod RegisterDocumentPasteEditProvider;

pub mod RegisterDocumentRangeFormattingEditProvider;

pub mod RegisterOnTypeFormattingEditProvider;
