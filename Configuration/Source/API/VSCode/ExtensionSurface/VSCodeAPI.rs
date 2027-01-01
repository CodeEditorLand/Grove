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
pub struct ExtensionSurfaceVSCodeAPI {
	/// Commands namespace
	pub commands: Arc<CommandNamespace>,

	/// Window namespace
	pub window: Arc<Window>,

	/// Workspace namespace
	pub workspace: Arc<Workspace>,

	/// Languages namespace
	pub languages: Arc<LanguageNamespace>,

	/// Extensions namespace
	pub extensions: Arc<ExtensionNamespace>,

	/// Environment namespace
	pub env: Arc<Environment>,

	/// Tasks namespace
	pub tasks: Arc<TasksNamespace>,

	/// Debug namespace
	pub debug: Arc<DebugNamespace>,

	/// SCM namespace
	pub scm: Arc<SCMNamespace>,

	/// Comments namespace
	pub comments: Arc<CommentsNamespace>,

	/// Notebooks namespace
	pub notebooks: Arc<NotebooksNamespace>,

	/// Webview namespace
	pub webview: Arc<WebviewNamespace>,

	/// Language-model namespace
	pub lm: Arc<LmNamespace>,

	/// Authentication namespace
	pub authentication: Arc<AuthenticationNamespace>,

	/// Testing namespace
	pub tests: Arc<TestingNamespace>,

	/// Terminal namespace
	pub terminal: Arc<TerminalNamespace>,

	/// Chat namespace
	pub chat: Arc<ChatNamespace>,

	/// Localization namespace
	pub l10n: Arc<L10nNamespace>,
}

use std::sync::Arc;

use crate::API::VSCode::{
	CommandSurface::{
		CommandNamespace::CommandSurfaceCommandNamespace as CommandNamespace,
		DebugNamespace::CommandSurfaceDebugNamespace as DebugNamespace,
		L10nNamespace::CommandSurfaceL10nNamespace as L10nNamespace,
		TestingNamespace::CommandSurfaceTestingNamespace as TestingNamespace,
	},
	ExtensionSurface::{
		AuthenticationNamespace::ExtensionSurfaceAuthenticationNamespace as AuthenticationNamespace,
		Environment::ExtensionSurfaceEnvironment as Environment,
		ExtensionNamespace::ExtensionSurfaceExtensionNamespace as ExtensionNamespace,
	},
	LanguageSurface::{
		CommentsNamespace::LanguageSurfaceCommentsNamespace as CommentsNamespace,
		LanguageNamespace::LanguageSurfaceLanguageNamespace as LanguageNamespace,
		LmNamespace::LanguageSurfaceLmNamespace as LmNamespace,
		SCMNamespace::LanguageSurfaceSCMNamespace as SCMNamespace,
	},
	WindowSurface::{
		ChatNamespace::WindowSurfaceChatNamespace as ChatNamespace,
		TerminalNamespace::WindowSurfaceTerminalNamespace as TerminalNamespace,
		WebviewNamespace::WindowSurfaceWebviewNamespace as WebviewNamespace,
		Window::WindowSurfaceWindow as Window,
	},
	WorkspaceSurface::{
		NotebooksNamespace::WorkspaceSurfaceNotebooksNamespace as NotebooksNamespace,
		TasksNamespace::WorkspaceSurfaceTasksNamespace as TasksNamespace,
		Workspace::WorkspaceSurfaceWorkspace as Workspace,
	},
};
