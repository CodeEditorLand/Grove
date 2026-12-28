//! # VSCode::ExtensionSurface::VSCodeAPI: the object an extension receives
//!
//! ## Contract
//!
//! - `Struct::new() -> Self` / `Default`: builds `commands`, `window`,
//!   `workspace`, `languages`, `tasks`, `debug`, `scm`, `comments`,
//!   `notebooks`, `webview`, `lm`, `authentication`, `tests`, `terminal`,
//!   `chat`, `extensions` and `env` plus `l10n` with no transport.
//! - `Struct::NewWithTransport(<Transport>) -> Self`: builds the facade sharing
//!   one transport across `commands`, `window`, `workspace`, `languages`,
//!   `tasks`, `debug`, `scm`, `comments`, `notebooks`, `webview`, `lm`,
//!   `authentication`, `tests`, `terminal`, `chat`, `extensions` and `l10n`;
//!   `env` shares the same transport for clipboard/external-URI round-trips.
//! - `MUST` give every namespace in one facade the same transport (mechanism:
//!   `Arc::clone` of one `Transport`).
//!
//! ## Limits
//!
//! - Does not install or validate extensions or commands.

pub mod Default;

pub mod New;

pub mod NewWithTransport;

/// VS Code API facade - the main entry point for extensions
#[derive(Debug, Clone)]
pub struct Struct {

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

use std::sync::Arc;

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
