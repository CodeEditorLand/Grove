//! # API::VSCode: the VS Code API facade module
//!
//! ## What this is
//!
//! The module interface for the VS Code API facade exposed to Grove
//! extensions (the `vscode.d.ts` surface): namespaces, providers, workspace,
//! window, environment and disposable children; it holds no definition of its
//! own.
//!
//! ## What it refuses
//!
//! - Nothing at this level: it is a declaration file; each child owns its
//!   facade contract and refusals.
//! Schema index: this file declares its children and holds no definition of its
//! own.

pub mod CommandNamespace;

pub mod CompletionItemProvider;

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

pub mod VSCodeAPI;

pub mod Window;

pub mod Workspace;

pub mod WorkspaceConfiguration;

#[cfg(test)]
mod Test;

// Re-exports for convenience
