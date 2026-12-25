//! # Types::Document: text document identifiers and items
//!
//! ## Contract
//!
//! - Declares the document children: `PartialResultParams`,
//!   `TextDocumentIdentifier`, `TextDocumentItem`,
//!   `VersionedTextDocumentIdentifier` and `WorkDoneProgressParams`.
//! - `MUST NOT` define a type in this file; each child owns its type's
//!   contract.
//!
//! ## Limits
//!
//! - Nothing at this level: declaration file; each child owns its type's
//!   contract.

pub mod PartialResultParams;

pub mod TextDocumentIdentifier;

pub mod TextDocumentItem;

pub mod VersionedTextDocumentIdentifier;

pub mod WorkDoneProgressParams;
