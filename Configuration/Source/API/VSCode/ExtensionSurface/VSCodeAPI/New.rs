//! # VSCode::ExtensionSurface::VSCodeAPI::New: the local facade
//!
//! ## Contract
//!
//! - `Struct::new() -> Self`: builds every namespace with no transport.
//!
//! ## Limits
//!
//! - Registrations are stored locally only.

impl Struct {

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
}

use std::sync::Arc;

use super::Struct;

use crate::API::VSCode::{
	CommandSurface::{
		CommandNamespace::Struct as CommandNamespace,
		DebugNamespace::Struct as DebugNamespace,
		L10nNamespace::Struct as L10nNamespace,
		TestingNamespace::Struct as TestingNamespace,
	},
	ExtensionSurface::{
		AuthenticationNamespace::Struct as AuthenticationNamespace,
		Environment::Struct as Environment,
		ExtensionNamespace::Struct as ExtensionNamespace,
	},
	LanguageSurface::{
		CommentsNamespace::Struct as CommentsNamespace,
		LanguageNamespace::Struct as LanguageNamespace,
		LmNamespace::Struct as LmNamespace,
		SCMNamespace::Struct as SCMNamespace,
	},
	WindowSurface::{
		ChatNamespace::Struct as ChatNamespace,
		TerminalNamespace::Struct as TerminalNamespace,
		WebviewNamespace::Struct as WebviewNamespace,
		Window::Struct as Window,
	},
	WorkspaceSurface::{
		NotebooksNamespace::Struct as NotebooksNamespace,
		TasksNamespace::Struct as TasksNamespace,
		Workspace::Struct as Workspace,
	},
};
