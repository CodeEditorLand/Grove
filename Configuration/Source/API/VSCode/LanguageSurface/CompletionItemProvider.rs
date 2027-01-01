//! # VSCode::LanguageSurface::CompletionItemProvider: schema index
//!
//! ## Contract
//!
//! - Declares the child modules `CompletionItemProvider`, `CompletionContext`
//!   and `CompletionTriggerKind`.
//! - `MUST NOT` define a completion provider item in this file; each child owns
//!   its definition.
//!
//! ## Limits
//!
//! - Nothing at this level: declaration file;
//!   `CompletionItemProvider::CompletionItemProviderCompletionItemProvider`
//!   owns the provider contract.

pub mod CompletionItemProvider;

pub mod CompletionContext;

pub mod CompletionTriggerKind;
