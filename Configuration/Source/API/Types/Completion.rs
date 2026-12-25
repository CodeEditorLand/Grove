//! # Types::Completion: completion items and their metadata
//!
//! ## Contract
//!
//! - Declares the completion children: `CompletionItem`,
//!   `CompletionItemDocumentation`, `CompletionItemDocumentationValue` and
//!   `CompletionItemKind`.
//! - `MUST NOT` define a type in this file; each child owns its type's
//!   contract.
//!
//! ## Limits
//!
//! - Nothing at this level: declaration file; each child owns its type's
//!   contract.

pub mod CompletionItem;

pub mod CompletionItemDocumentation;

pub mod CompletionItemDocumentationValue;

pub mod CompletionItemKind;
