//! # VSCode::VSCodeAPI: the object an extension receives
//!
//! ## What this is
//!
//! The composed `vscode` surface: commands, window, workspace, languages,
//! extensions and environment, each built over one transport.
//!
//! ## What it refuses
//!
//! - A per-namespace transport: every namespace is constructed from the same
//!   transport, so a command and a window message cannot reach different hosts.

use std::sync::Arc;

use crate::{
	API::Types::{
		CompletionItem::CompletionItem,
		CompletionItemDocumentation::Enum as CompletionItemDocumentation,
		CompletionItemDocumentationValue::Struct as CompletionItemDocumentationValue,
		CompletionItemKind::Enum as CompletionItemKind,
		CreateFileOptions::Struct as CreateFileOptions,
		CreateFileParams::Struct as CreateFileParams,
		Diagnostic::Diagnostic,
		DiagnosticCode::Enum as DiagnosticCode,
		DiagnosticRelatedInformation::Struct as DiagnosticRelatedInformation,
		DiagnosticSeverity::Enum as DiagnosticSeverity,
		DiagnosticTag::Enum as DiagnosticTag,
		FileCreate::Struct as FileCreate,
		Location::Location,
		PartialResultParams::Struct as PartialResultParams,
		Position::Position,
		Range::Range,
		TextDocumentIdentifier::TextDocumentIdentifier,
		TextDocumentItem::TextDocumentItem,
		TextEdit::TextEdit,
		VersionedTextDocumentIdentifier::VersionedTextDocumentIdentifier,
		WorkDoneProgressParams::Struct as WorkDoneProgressParams,
		WorkspaceEdit::WorkspaceEdit,
	},
	Transport::Strategy::Transport,
};
use super::{
	CommandNamespace::CommandNamespace,
	Environment::Environment,
	ExtensionNamespace::ExtensionNamespace,
	LanguageNamespace::LanguageNamespace,
	Window::Window,
	Workspace::Workspace,
};

/// VS Code API facade - the main entry point for extensions
#[derive(Debug, Clone)]
pub struct VSCodeAPI {
	/// Commands namespace
	pub commands:Arc<CommandNamespace>,

	/// Window namespace
	pub window:Arc<Window>,

	/// Workspace namespace
	pub workspace:Arc<Workspace>,

	/// Languages namespace
	pub languages:Arc<LanguageNamespace>,

	/// Extensions namespace
	pub extensions:Arc<ExtensionNamespace>,

	/// Environment namespace
	pub env:Arc<Environment>,
}

impl VSCodeAPI {
	/// Create a new VS Code API facade (no transport - registrations stored
	/// locally only)
	pub fn new() -> Self {
		Self {
			commands:Arc::new(CommandNamespace::new()),

			window:Arc::new(Window::new()),

			workspace:Arc::new(Workspace::new()),

			languages:Arc::new(LanguageNamespace::new()),

			extensions:Arc::new(ExtensionNamespace::new()),

			env:Arc::new(Environment::new()),
		}
	}

	/// Create a VS Code API facade wired to a Mountain transport.
	/// Provider registrations will be forwarded to Mountain via
	/// `send_no_response`.
	pub fn new_with_transport(transport:Arc<Transport>) -> Self {
		Self {
			commands:Arc::new(CommandNamespace::new_with_transport(
				Arc::clone(&transport),
			)),

			window:Arc::new(Window::new_with_transport(Arc::clone(&transport))),

			workspace:Arc::new(Workspace::new_with_transport(Arc::clone(
				&transport,
			))),

			languages:Arc::new(LanguageNamespace::new_with_transport(
				Arc::clone(&transport),
			)),

			extensions:Arc::new(ExtensionNamespace::new()),

			env:Arc::new(Environment::new()),
		}
	}
}

impl Default for VSCodeAPI {
	fn default() -> Self { Self::new() }
}
