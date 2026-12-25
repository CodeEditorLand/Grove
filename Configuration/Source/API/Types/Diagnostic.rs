//! # Types::Diagnostic: diagnostic messages and their metadata
//!
//! ## Contract
//!
//! - Declares the diagnostic children: `Diagnostic`, `DiagnosticCode`,
//!   `DiagnosticRelatedInformation`, `DiagnosticSeverity` and `DiagnosticTag`.
//! - `MUST NOT` define a type in this file; each child owns its type's
//!   contract.
//!
//! ## Limits
//!
//! - Nothing at this level: declaration file; each child owns its type's
//!   contract.

pub mod Diagnostic;

pub mod DiagnosticCode;

pub mod DiagnosticRelatedInformation;

pub mod DiagnosticSeverity;

pub mod DiagnosticTag;
