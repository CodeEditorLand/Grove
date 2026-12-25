//! # VSCode::LanguageSurface::LanguageNamespace::Methods::Providers::Intelligence: Intelligence methods
//!
//! ## Contract
//!
//! - Declares the children `RegisterCodeLensProvider`,
//!   `RegisterCompletionItemProvider`, `RegisterEvaluatableExpressionProvider`,
//!   `RegisterHoverProvider`, `RegisterInlayHintsProvider`,
//!   `RegisterInlineCompletionItemProvider`, `RegisterInlineValuesProvider`,
//!   `RegisterSignatureHelpProvider`; each leaf holds one single-method `impl
//!   Struct`.
//! - `MUST NOT` define a method in this file; each child owns one.
//!
//! ## Limits
//!
//! - Nothing at this level: declaration file; each category owns its methods.

pub mod RegisterCodeLensProvider;

pub mod RegisterCompletionItemProvider;

pub mod RegisterEvaluatableExpressionProvider;

pub mod RegisterHoverProvider;

pub mod RegisterInlayHintsProvider;

pub mod RegisterInlineCompletionItemProvider;

pub mod RegisterInlineValuesProvider;

pub mod RegisterSignatureHelpProvider;
