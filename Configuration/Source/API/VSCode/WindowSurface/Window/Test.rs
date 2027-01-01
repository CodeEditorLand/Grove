//! # VSCode::WindowSurface::Window::Test: Window tests
//!
//! ## Contract
//!
//! - Covers quick-pick/input/dialog/text-document defaults without a transport
//!   and disposable registrations.
//! - `MUST NOT` ship: the module compiles only under `#[cfg(test)]`.
//!
//! ## Limits
//!
//! - No test here talks to a live Mountain host.

#[cfg(test)]
mod Test {
	#[tokio::test]
	async fn ShowQuickPickAndInputBoxReturnNoneWithoutTransport() {
		let Window = Window::new();

		assert_eq!(
			Window.ShowQuickPick(vec!["one".to_string()]).await,

			Ok(None)
		);

		assert_eq!(Window.ShowInputBox("Prompt".to_string()).await, Ok(None));

		assert_eq!(
			Window.ShowSaveDialog(serde_json::json!({})).await,

			Ok(None)
		);

		assert_eq!(
			Window.ShowOpenDialog(serde_json::json!({})).await,

			Ok(Vec::new())
		);

		assert_eq!(
			Window.ShowTextDocument("file:///tmp/water".to_string()).await,

			Ok(None)
		);
	}

	#[test]
	fn StatusBarMessageAndRegistrationsAreDisposable() {
		let Window = Window::new();

		let Status = Window.SetStatusBarMessage("Ready", Some(1000));

		let View = Window.RegisterWebviewViewProvider("water.view");

		let Event = Window.OnDidChangeActiveTextEditor();

		assert_eq!(Window.ActiveRegistrationCount(), 2);

		View.dispose();

		Event.dispose();

		Status.dispose();

		assert_eq!(Window.ActiveRegistrationCount(), 0);
	}

	use crate::API::VSCode::WindowSurface::Window::WindowSurfaceWindow as Window;
}
