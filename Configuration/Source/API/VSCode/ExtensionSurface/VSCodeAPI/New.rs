//! # VSCode::ExtensionSurface::VSCodeAPI::New: the local facade
//!
//! ## Contract
//!
//! - `Struct::new() -> Self`: builds every namespace with no transport.
//!
//! ## Limits
//!
//! - Registrations are stored locally only.

impl ExtensionSurfaceVSCodeAPI {
	/// Create a new VS Code API facade (no transport - registrations stored
	/// locally only)
	pub fn new() -> Self {
		Self {
			commands: Arc::new(CommandNamespace::new()),

			env: Arc::new(Environment::new()),

			extensions: Arc::new(ExtensionNamespace::new()),

			languages: Arc::new(LanguageNamespace::new()),

			tasks: Arc::new(TasksNamespace::new()),

			debug: Arc::new(DebugNamespace::new()),

			scm: Arc::new(SCMNamespace::new()),

			comments: Arc::new(CommentsNamespace::new()),

			notebooks: Arc::new(NotebooksNamespace::new()),

			webview: Arc::new(WebviewNamespace::new()),

			lm: Arc::new(LmNamespace::new()),

			authentication: Arc::new(AuthenticationNamespace::new()),

			tests: Arc::new(TestingNamespace::new()),

			terminal: Arc::new(TerminalNamespace::new()),

			chat: Arc::new(ChatNamespace::new()),

			l10n: Arc::new(L10nNamespace::new()),

			window: Arc::new(Window::new()),

			workspace: Arc::new(Workspace::new()),
		}
	}
}

use std::sync::Arc;

use super::ExtensionSurfaceVSCodeAPI;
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
