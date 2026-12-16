//! # Types: the shared VS Code API types
//!
//! ## What this is
//!
//! Schema index: every type the facade shares lives in its own file beside
//! this one. The index declares them and holds no definition of its own.
//!
//! ## What it refuses
//!
//! - A definition at the index: each type has its own address, so this file
//!   cannot become a second home for any of them.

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
