//! # API::VSCode: the VS Code API facade module
//!
//! ## Contract
//!
//! - Declares the facade category children: `CommandSurface`
//!   (`CommandNamespace`, `DebugNamespace`, `TestingNamespace`,
//!   `L10nNamespace`, `DiagnosticCollection`), `Contract` (`Disposable`,
//!   `Registration`, `ProviderStore`, `DocumentFilter`, `DocumentSelector`),
//!   `ExtensionSurface` (`Extension`, `ExtensionNamespace`,
//!   `AuthenticationNamespace`, `Environment`, `VSCodeAPI`), `LanguageSurface`
//!   (`LanguageNamespace`, `CompletionItemProvider`, `CommentsNamespace`,
//!   `SCMNamespace`, `LmNamespace`), `WindowSurface` (`Window`,
//!   `OutputChannel`, `TerminalNamespace`, `WebviewNamespace`, `ChatNamespace`)
//!   and `WorkspaceSurface` (`Workspace`, `WorkspaceFS`,
//!   `WorkspaceConfiguration`, `TasksNamespace`, `NotebooksNamespace`).
//! - `MUST NOT` define a facade type in this file; each child owns its
//!   definition.
//!
//! ## Limits
//!
//! - Nothing at this level: declaration file; each child owns its facade
//!   contract and refusals.

pub mod CommandSurface;

pub mod Contract;

pub mod ExtensionSurface;

pub mod LanguageSurface;

pub mod WindowSurface;

pub mod WorkspaceSurface;

#[cfg(test)]
mod Test;

// Re-exports for convenience
