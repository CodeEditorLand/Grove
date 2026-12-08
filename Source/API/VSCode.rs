//! VS Code API Facade Module
//!
//! Provides the VS Code API facade for Grove extensions.
//! This implements the interface described in vscode.d.ts for extension
//! compatibility.
//!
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
mod Tests;

// Re-exports for convenience
