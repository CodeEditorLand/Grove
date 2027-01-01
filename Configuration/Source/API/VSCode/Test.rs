//! # VSCode::Test: the API surface tests
//!
//! ## Contract
//!
//! - `test_vscode_api_creation`, `test_position_operations`,
//!   `test_output_channel`, `test_disposable`: exercise API construction,
//!   `Position`, `OutputChannel` logging and `Disposable` disposal.
//! - `MUST` compile only under `#[cfg(test)]`.
//!
//! ## Limits
//!
//! - Does not exercise transport forwarding or Mountain interactions.

#[cfg(test)]
mod Test {
	/// Constructing the facade succeeds with default namespaces.
	#[test]
	fn test_vscode_api_creation() {
		let _api = VSCodeAPI::new();

		// Arc fields are always initialized, so just verify creation works
	}

	/// `Position::new` stores the given line and character.
	#[test]
	fn test_position_operations() {
		let pos = Position::new(5, 10);

		assert_eq!(pos.line, 5);

		assert_eq!(pos.character, 10);
	}

	/// Appending a line to an output channel does not fail.
	#[test]
	fn test_output_channel() {
		OutputChannel::new("test".to_string()).AppendLine("test message");
	}

	/// Disposing a no-op handle succeeds.
	#[test]
	fn test_disposable() { Disposable::new().dispose(); }

	/// The `tasks`, `debug` and `scm` namespaces are wired into the facade and
	/// their registration stores start empty; `ExecuteTask` refuses without a
	/// transport.
	#[test]
	fn test_tasks_debug_scm_namespaces() {
		let API = VSCodeAPI::new();

		assert_eq!(API.tasks.ActiveRegistrationCount(), 0);

		assert_eq!(API.debug.ActiveRegistrationCount(), 0);

		assert_eq!(API.scm.ActiveRegistrationCount(), 0);

		assert_eq!(API.comments.ActiveRegistrationCount(), 0);

		assert_eq!(API.notebooks.ActiveRegistrationCount(), 0);

		assert_eq!(API.webview.ActiveRegistrationCount(), 0);

		assert_eq!(API.lm.ActiveRegistrationCount(), 0);

		assert_eq!(API.authentication.ActiveRegistrationCount(), 0);

		assert_eq!(API.tests.ActiveRegistrationCount(), 0);

		assert_eq!(API.terminal.ActiveRegistrationCount(), 0);

		assert_eq!(API.chat.ActiveRegistrationCount(), 0);

		let TaskDisposable = API.tasks.RegisterTaskProvider("npm");

		let DebugDisposable =
			API.debug.RegisterDebugConfigurationProvider("node");

		let SCMDisposable = API.scm.RegisterSourceControl("git", "Git");

		let CommentsDisposable =
			API.comments.CreateCommentController("water", "Water");

		let NotebooksDisposable =
			API.notebooks.RegisterNotebookSerializer("water", "Water");

		let WebviewDisposable =
			API.webview.CreateWebviewPanel("water", "Water");

		let LmDisposable = API.lm.RegisterChatModelProvider("water", "Water");

		let AuthenticationDisposable =
			API.authentication.RegisterAuthenticationProvider("water", "Water");

		let TestingDisposable =
			API.tests.RegisterTestController("water", "Water");

		let TerminalDisposable =
			API.terminal.CreateTerminal("water", "/bin/zsh");

		let ChatDisposable = API.chat.RegisterChatParticipant("water", "Water");

		assert_eq!(API.tasks.ActiveRegistrationCount(), 1);

		assert_eq!(API.debug.ActiveRegistrationCount(), 1);

		assert_eq!(API.scm.ActiveRegistrationCount(), 1);

		assert_eq!(API.comments.ActiveRegistrationCount(), 1);

		assert_eq!(API.notebooks.ActiveRegistrationCount(), 1);

		assert_eq!(API.webview.ActiveRegistrationCount(), 1);

		assert_eq!(API.lm.ActiveRegistrationCount(), 1);

		assert_eq!(API.authentication.ActiveRegistrationCount(), 1);

		assert_eq!(API.tests.ActiveRegistrationCount(), 1);

		assert_eq!(API.terminal.ActiveRegistrationCount(), 1);

		assert_eq!(API.chat.ActiveRegistrationCount(), 1);

		TaskDisposable.dispose();

		DebugDisposable.dispose();

		SCMDisposable.dispose();

		CommentsDisposable.dispose();

		NotebooksDisposable.dispose();

		WebviewDisposable.dispose();

		LmDisposable.dispose();

		AuthenticationDisposable.dispose();

		TestingDisposable.dispose();

		TerminalDisposable.dispose();

		ChatDisposable.dispose();

		assert_eq!(API.tasks.ActiveRegistrationCount(), 0);

		assert_eq!(API.debug.ActiveRegistrationCount(), 0);

		assert_eq!(API.scm.ActiveRegistrationCount(), 0);

		assert_eq!(API.comments.ActiveRegistrationCount(), 0);

		assert_eq!(API.notebooks.ActiveRegistrationCount(), 0);

		assert_eq!(API.webview.ActiveRegistrationCount(), 0);

		assert_eq!(API.lm.ActiveRegistrationCount(), 0);

		assert_eq!(API.authentication.ActiveRegistrationCount(), 0);

		assert_eq!(API.tests.ActiveRegistrationCount(), 0);

		assert_eq!(API.terminal.ActiveRegistrationCount(), 0);

		assert_eq!(API.chat.ActiveRegistrationCount(), 0);

		assert!(API.tasks.ExecuteTask(serde_json::json!({})).is_err());
	}

	#[test]
	fn GetCommandsListsLocalRegistrations() {
		let API = VSCodeAPI::new();

		let _ = API
			.commands
			.RegisterCommand(
				"water.second".to_string(),

				Box::new(|_| Ok(serde_json::json!(null))),
			)
			.expect("register second");

		let _ = API
			.commands
			.RegisterCommand(
				"water.first".to_string(),

				Box::new(|_| Ok(serde_json::json!(null))),
			)
			.expect("register first");

		assert_eq!(
			API.commands.GetCommands(),

			vec!["water.first".to_string(), "water.second".to_string()]
		);
	}

	use crate::API::{
		Types::Geometry::Position::GeometryPosition as Position,
		VSCode::{
			Contract::Disposable::ContractDisposable as Disposable,
			ExtensionSurface::VSCodeAPI::ExtensionSurfaceVSCodeAPI as VSCodeAPI,
			WindowSurface::OutputChannel::WindowSurfaceOutputChannel as OutputChannel,
		},
	};
}
