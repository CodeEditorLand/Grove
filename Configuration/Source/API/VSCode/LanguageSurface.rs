//! # API::VSCode::LanguageSurface: the `vscode.languages` surface and its siblings
//!
//! ## Contract
//!
//! - Declares the language-surface children: `LanguageNamespace`,
//!   `CompletionItemProvider`, `CommentsNamespace`, `SCMNamespace` and
//!   `LmNamespace`.
//! - `MUST NOT` define a facade type in this file; each child owns its
//!   definition.
//!
//! ## Limits
//!
//! - Nothing at this level: declaration file; each child owns its surface
//!   contract and refusals.

pub mod CommentsNamespace;

pub mod CompletionItemProvider;

pub mod LanguageNamespace;

pub mod LmNamespace;

pub mod SCMNamespace;
