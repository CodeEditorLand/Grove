//! # VSCode::VSCodeAPI: the object an extension receives
//!
//! ## Contract
//!
//! - `new() -> Self` / `Default`: builds `commands`, `window`, `workspace`,
//!   `languages`, `tasks`, `debug`, `scm`, `comments`, `notebooks`, `webview`,
//!   `lm`, `authentication`, `tests`, `terminal`, `chat`, `extensions` and
//!   `env` plus `l10n` with no transport.
//! - `NewWithTransport(<Transport>) -> Self`: builds the facade sharing one
//!   transport across `commands`, `window`, `workspace`, `languages`, `tasks`,
//!   `debug`, `scm`, `comments`, `notebooks`, `webview`, `lm`,
//!   `authentication`, `tests`, `terminal`, `chat`, `extensions` and `l10n`;
//!   `env` shares the same transport for clipboard/external-URI round-trips.
//! - `MUST` give every namespace in one facade the same transport (mechanism:
//!   `Arc::clone` of one `Transport`).
//!
//! ## Limits
//!
//! - Does not install or validate extensions or commands.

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
	AuthenticationNamespace::AuthenticationNamespace,
	ChatNamespace::ChatNamespace,
	CommandNamespace::CommandNamespace,
	CommentsNamespace::CommentsNamespace,
	DebugNamespace::DebugNamespace,
	Environment::Environment,
	ExtensionNamespace::ExtensionNamespace,
	L10nNamespace::L10nNamespace,
	LanguageNamespace::LanguageNamespace,
	LmNamespace::LmNamespace,
	NotebooksNamespace::NotebooksNamespace,
	SCMNamespace::SCMNamespace,
	TasksNamespace::TasksNamespace,
	TerminalNamespace::TerminalNamespace,
	TestingNamespace::TestingNamespace,
	WebviewNamespace::WebviewNamespace,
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

	/// Tasks namespace
	pub tasks:Arc<TasksNamespace>,

	/// Debug namespace
	pub debug:Arc<DebugNamespace>,

	/// SCM namespace
	pub scm:Arc<SCMNamespace>,

	/// Comments namespace
	pub comments:Arc<CommentsNamespace>,

	/// Notebooks namespace
	pub notebooks:Arc<NotebooksNamespace>,

	/// Webview namespace
	pub webview:Arc<WebviewNamespace>,

	/// Language-model namespace
	pub lm:Arc<LmNamespace>,

	/// Authentication namespace
	pub authentication:Arc<AuthenticationNamespace>,

	/// Testing namespace
	pub tests:Arc<TestingNamespace>,

	/// Terminal namespace
	pub terminal:Arc<TerminalNamespace>,

	/// Chat namespace
	pub chat:Arc<ChatNamespace>,

	/// Localization namespace
	pub l10n:Arc<L10nNamespace>,
}

impl VSCodeAPI {
	/// Create a new VS Code API facade (no transport - registrations stored
	/// locally only)
	pub fn new() -> Self {
		Self {
			commands:Arc::new(CommandNamespace::new()),

			env:Arc::new(Environment::new()),

			extensions:Arc::new(ExtensionNamespace::new()),

			languages:Arc::new(LanguageNamespace::new()),

			tasks:Arc::new(TasksNamespace::new()),

			debug:Arc::new(DebugNamespace::new()),

			scm:Arc::new(SCMNamespace::new()),

			comments:Arc::new(CommentsNamespace::new()),

			notebooks:Arc::new(NotebooksNamespace::new()),

			webview:Arc::new(WebviewNamespace::new()),

			lm:Arc::new(LmNamespace::new()),

			authentication:Arc::new(AuthenticationNamespace::new()),

			tests:Arc::new(TestingNamespace::new()),

			terminal:Arc::new(TerminalNamespace::new()),

			chat:Arc::new(ChatNamespace::new()),

			l10n:Arc::new(L10nNamespace::new()),

			window:Arc::new(Window::new()),

			workspace:Arc::new(Workspace::new()),
		}
	}

	/// Create a VS Code API facade wired to a Mountain transport.
	/// Provider registrations will be forwarded to Mountain via
	/// `SendNoResponse`.
	pub fn NewWithTransport(transport:Arc<Transport>) -> Self {
		Self {
			commands:Arc::new(CommandNamespace::NewWithTransport(Arc::clone(
				&transport,
			))),

			env:Arc::new(Environment::NewWithTransport(Arc::clone(
				&transport,
			))),

			extensions:Arc::new(ExtensionNamespace::NewWithTransport(
				Arc::clone(&transport),
			)),

			languages:Arc::new(LanguageNamespace::NewWithTransport(
				Arc::clone(&transport),
			)),

			tasks:Arc::new(TasksNamespace::NewWithTransport(Arc::clone(
				&transport,
			))),

			debug:Arc::new(DebugNamespace::NewWithTransport(Arc::clone(
				&transport,
			))),

			scm:Arc::new(SCMNamespace::NewWithTransport(Arc::clone(
				&transport,
			))),

			comments:Arc::new(CommentsNamespace::NewWithTransport(Arc::clone(
				&transport,
			))),

			notebooks:Arc::new(NotebooksNamespace::NewWithTransport(
				Arc::clone(&transport),
			)),

			webview:Arc::new(WebviewNamespace::NewWithTransport(Arc::clone(
				&transport,
			))),

			lm:Arc::new(LmNamespace::NewWithTransport(Arc::clone(&transport))),

			authentication:Arc::new(AuthenticationNamespace::NewWithTransport(
				Arc::clone(&transport),
			)),

			tests:Arc::new(TestingNamespace::NewWithTransport(Arc::clone(
				&transport,
			))),

			terminal:Arc::new(TerminalNamespace::NewWithTransport(Arc::clone(
				&transport,
			))),

			chat:Arc::new(ChatNamespace::NewWithTransport(Arc::clone(
				&transport,
			))),

			l10n:Arc::new(L10nNamespace::NewWithTransport(Arc::clone(
				&transport,
			))),

			window:Arc::new(Window::NewWithTransport(Arc::clone(&transport))),

			workspace:Arc::new(Workspace::NewWithTransport(Arc::clone(
				&transport,
			))),
		}
	}
}

impl Default for VSCodeAPI {
	fn default() -> Self { Self::new() }
}
