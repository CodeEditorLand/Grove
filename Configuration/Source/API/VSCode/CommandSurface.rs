//! # API::VSCode::CommandSurface: command, debug, test and l10n surfaces
//!
//! ## Contract
//!
//! - Declares the command-surface children: `CommandNamespace`,
//!   `DebugNamespace`, `TestingNamespace`, `L10nNamespace` and
//!   `DiagnosticCollection`.
//! - `MUST NOT` define a facade type in this file; each child owns its
//!   definition.
//!
//! ## Limits
//!
//! - Nothing at this level: declaration file; each child owns its surface
//!   contract and refusals.

pub mod CommandNamespace;

pub mod DebugNamespace;

pub mod DiagnosticCollection;

pub mod L10nNamespace;

pub mod TestingNamespace;
