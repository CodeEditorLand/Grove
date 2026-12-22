//! # API::VSCode: the VS Code API facade module
//!
//! ## Contract
//!
//! - Declares the facade children: `CommandNamespace`,
//!   `CompletionItemProvider`, `DebugNamespace`, `DiagnosticCollection`,
//!   `Disposable`, `DocumentFilter`, `DocumentSelector`, `Environment`,
//!   `Extension`, `ExtensionNamespace`, `LanguageNamespace`, `OutputChannel`,
//!   `ProviderStore`, `SCMNamespace`, `CommentsNamespace`,
//!   `NotebooksNamespace`, `Registration`, `WebviewNamespace`, `LmNamespace`,
//!   `AuthenticationNamespace`, `TestingNamespace`, `TerminalNamespace`,
//!   `ChatNamespace`, `TasksNamespace`, `L10nNamespace`, `VSCodeAPI`, `Window`,
//!   `Workspace`, `WorkspaceFs` and `WorkspaceConfiguration`.
//! - `MUST NOT` define a facade type in this file; each child owns its
//!   definition.
//!
//! ## Limits
//!
//! - Nothing at this level: declaration file; each child owns its facade
//!   contract and refusals.

pub mod CommandNamespace;

pub mod CompletionItemProvider;

/// The `vscode.debug` surface.
pub mod DebugNamespace;

pub mod DiagnosticCollection;

pub mod Disposable;

pub mod DocumentFilter;

pub mod DocumentSelector;

pub mod Environment;

pub mod Extension;

pub mod ExtensionNamespace;

pub mod LanguageNamespace;

pub mod OutputChannel;

pub mod ProviderStore;

/// The `vscode.scm` surface.
pub mod SCMNamespace;

/// The `vscode.comments` surface.
pub mod CommentsNamespace;

/// The `vscode.notebooks` surface.
pub mod NotebooksNamespace;

/// One registration in a VSCode API namespace.
pub mod Registration;

/// The `vscode.window.createWebviewPanel` surface.
pub mod WebviewNamespace;

/// The `vscode.lm` surface.
pub mod LmNamespace;

/// The `vscode.authentication` surface.
pub mod AuthenticationNamespace;

/// The `vscode.tests` surface.
pub mod TestingNamespace;

/// The `vscode.window.createTerminal` surface.
pub mod TerminalNamespace;

/// The `vscode.chat` surface.
pub mod ChatNamespace;

/// The `vscode.tasks` surface.
pub mod TasksNamespace;

/// The `vscode.l10n` surface.
pub mod L10nNamespace;

pub mod VSCodeAPI;

pub mod Window;

pub mod Workspace;

pub mod WorkspaceFs;

pub mod WorkspaceConfiguration;

#[cfg(test)]
mod Test;

// Re-exports for convenience
