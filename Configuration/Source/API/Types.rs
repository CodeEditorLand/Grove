//! # Types: the shared VS Code API types
//!
//! ## Contract
//!
//! - Declares the category children: `Completion` (`CompletionItem`,
//!   `CompletionItemKind`, `CompletionItemDocumentation`,
//!   `CompletionItemDocumentationValue`), `Diagnostic` (`Diagnostic`,
//!   `DiagnosticSeverity`, `DiagnosticCode`, `DiagnosticTag`,
//!   `DiagnosticRelatedInformation`), `Document` (`PartialResultParams`,
//!   `WorkDoneProgressParams`, `TextDocumentIdentifier`,
//!   `VersionedTextDocumentIdentifier`, `TextDocumentItem`), `File`
//!   (`CreateFileParams`, `FileCreate`, `CreateFileOptions`) and `Geometry`
//!   (`Position`, `Range`, `Location`, `TextEdit`, `WorkspaceEdit`).
//! - `MUST NOT` define a type in this file; each type has its own module
//!   address under its category.
//!
//! ## Limits
//!
//! - Nothing at this level: declaration file; each category owns its types'
//!   contracts.

pub mod Completion;

pub mod Diagnostic;

pub mod Document;

pub mod File;

pub mod Geometry;
