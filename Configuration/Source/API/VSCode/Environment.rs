//! # VSCode::Environment: the `vscode.env` surface
//!
//! ## What this is
//!
//! Answers the two questions an extension asks about its environment: the value
//! of a variable, and which platform it is running on.
//!
//! ## What it refuses
//!
//! - A fabricated variable: a missing name returns `None` rather than an empty
//!   string, so "unset" and "set to nothing" stay distinguishable.
//! - A runtime platform answer: `IsWindows` is a `cfg!`, so it reports the
//!   target the binary was built for.

/// Environment namespace
#[derive(Debug, Clone)]
pub struct Environment;

impl Environment {
	/// Create a new Environment instance
	pub fn new() -> Self { Self }

	/// Get environment variable
	pub fn GetEnvVar(&self, name:String) -> Option<String> {
		std::env::var(name).ok()
	}

	/// Check if running on a specific platform
	pub fn IsWindows(&self) -> bool { cfg!(windows) }

	/// Check if running on macOS
	pub fn IsMac(&self) -> bool { cfg!(target_os = "macos") }

	/// Check if running on Linux
	pub fn IsLinux(&self) -> bool { cfg!(target_os = "linux") }

	/// Get the app name
	pub fn AppName(&self) -> String { "VS Code".to_string() }

	/// Get the app root
	pub fn AppRoot(&self) -> Option<String> {
		std::env::var("VSCODE_APP_ROOT").ok()
	}
}
