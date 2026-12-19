//! # Types: the shared VS Code API types
//!
//! ## Contract
//!
//! - Declares one child module per shared type: `Position`, `Range`,
//!   `Location`, `Diagnostic`, `DiagnosticSeverity`, `DiagnosticCode`,
//!   `DiagnosticTag`, `DiagnosticRelatedInformation`, `TextEdit`,
//!   `WorkspaceEdit`, `CompletionItem`, `CompletionItemKind`,
//!   `CompletionItemDocumentation`, `CompletionItemDocumentationValue`,
//!   `PartialResultParams`, `WorkDoneProgressParams`, `TextDocumentIdentifier`,
//!   `VersionedTextDocumentIdentifier`, `TextDocumentItem`, `CreateFileParams`,
//!   `FileCreate` and `CreateFileOptions`.
//! - `MUST NOT` define a type in this file; each type has its own module
//!   address.
//!
//! ## Limits
//!
//! - Nothing at this level: declaration file; each child owns its type's
//!   contract.

pub mod Position;

pub mod Range;

pub mod Location;

pub mod Diagnostic;

pub mod DiagnosticSeverity;

pub mod DiagnosticCode;

pub mod DiagnosticTag;

pub mod DiagnosticRelatedInformation;

pub mod TextEdit;

pub mod WorkspaceEdit;

pub mod CompletionItem;

pub mod CompletionItemKind;

pub mod CompletionItemDocumentation;

pub mod CompletionItemDocumentationValue;

pub mod PartialResultParams;

pub mod WorkDoneProgressParams;

pub mod TextDocumentIdentifier;

pub mod VersionedTextDocumentIdentifier;

pub mod TextDocumentItem;

pub mod CreateFileParams;

pub mod FileCreate;

pub mod CreateFileOptions;
