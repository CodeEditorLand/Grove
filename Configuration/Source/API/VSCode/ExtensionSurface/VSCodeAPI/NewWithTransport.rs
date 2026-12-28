//! # VSCode::ExtensionSurface::VSCodeAPI::NewWithTransport: the wired facade
//!
//! ## Contract
//!
//! - `Struct::NewWithTransport(<Transport>) -> Self`: builds the facade sharing
//!   one transport across every namespace.
//! - `MUST` give every namespace the same transport (mechanism: `Arc::clone` of
//!   one `Transport`).
//!
//! ## Limits
//!
//! - Does not connect the transport.

impl Struct {

	/// Create a VS Code API facade wired to a Mountain transport.
	/// Provider registrations will be forwarded to Mountain via
	/// `SendNoResponse`.
	pub fn NewWithTransport(transport:Arc<Transport>) -> Self {
		Self {
			commands:Arc::new(CommandNamespace::NewWithTransport(Arc::clone(
				&transport,
			))),

			env:Arc::new(Environment::NewWithTransport(Arc::clone(&transport))),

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

use std::sync::Arc;

use super::Struct;

use crate::{
	API::VSCode::{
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
	},
	Transport::Strategy::Transport::Enum as Transport,
};
