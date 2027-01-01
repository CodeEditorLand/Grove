//! # VSCode::WorkspaceSurface::Workspace::Test: workspace tests
//!
//! ## Contract
//!
//! - Covers empty find/open without transport, relative-path stripping and
//!   disposable registrations.
//! - `MUST NOT` ship: the module compiles only under `#[cfg(test)]`.
//!
//! ## Limits
//!
//! - No test here talks to a live Mountain host.

#[cfg(test)]
mod Test {
	#[tokio::test]
	async fn FindFilesAndOpenTextDocumentReturnEmptyWithoutTransport() {
		let Workspace = Workspace::new();

		assert_eq!(Workspace.FindFiles(None, None).await, Ok(Vec::new()));

		assert_eq!(
			Workspace.OpenTextDocument("file:///tmp/water".to_string()).await,
			Ok(None)
		);
	}

	#[test]
	fn AsRelativePathStripsFolderRoot() {
		let Root = std::env::temp_dir().join("grove-workspace-relative-test");

		let RootText = Root.to_string_lossy().replace('\\', "/");

		let URI = if RootText.starts_with('/') {
			format!("file://{RootText}")
		} else {
			format!("file:///{RootText}")
		};

		let Workspace = Workspace::new();

		Workspace.Prime(vec![WorkspaceFolder {
			uri: URI,
			name: "root".to_string(),
			index: 0,
		}]);

		assert_eq!(
			Workspace.AsRelativePath(
				&Root.join("src").join("main.rs").to_string_lossy()
			),
			std::path::Path::new("src").join("main.rs").display().to_string()
		);
	}

	#[test]
	fn WorkspaceRegistrationsAreDisposable() {
		let Workspace = Workspace::new();

		let Watcher = Workspace.CreateFileSystemWatcher("**/*.rs");

		let Event = Workspace.OnDidChangeTextDocument();

		let Provider = Workspace.RegisterTextDocumentContentProvider("water");

		assert_eq!(Workspace.ActiveRegistrationCount(), 3);

		Watcher.dispose();

		Event.dispose();

		Provider.dispose();

		assert_eq!(Workspace.ActiveRegistrationCount(), 0);
	}

	use crate::API::VSCode::WorkspaceSurface::Workspace::{
		WorkspaceFolder::WorkspaceWorkspaceFolder as WorkspaceFolder,
		WorkspaceSurfaceWorkspace as Workspace,
	};
}
