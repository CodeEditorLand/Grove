//! # VSCode::Environment: the `vscode.env` surface
//!
//! ## Contract
//!
//! - `GetEnvVar(<Name>) -> Option<String>`: returns the process environment
//!   value, or `None` when unset or not valid Unicode.
//! - `IsWindows()`, `IsMac()`, `IsLinux() -> bool`: report the target the
//!   binary was compiled for via `cfg!`.
//! - `AppName() -> String`: returns the constant `"VS Code"`.
//! - `AppRoot() -> Option<String>`: returns `VSCODE_APP_ROOT` when set.
//!
//! ## Limits
//!
//! - Reports the compile-time target, not the runtime platform.
//! - Does not validate or normalise environment values; `AppName` is a
//!   constant, not read from configuration.

/// Environment namespace
#[derive(Debug, Clone)]
pub struct Environment;

impl Environment {

	/// Create a new Environment instance
	pub fn new() -> Self { Self }

	/// Get an environment variable; `None` when unset or not valid Unicode.
	pub fn GetEnvVar(&self, name:String) -> Option<String> {
		std::env::var(name).ok()
	}

	/// Check if running on a specific platform (compile-time target).
	pub fn IsWindows(&self) -> bool { cfg!(windows) }

	/// Check if running on macOS (compile-time target).
	pub fn IsMac(&self) -> bool { cfg!(target_os = "macos") }

	/// Check if running on Linux (compile-time target).
	pub fn IsLinux(&self) -> bool { cfg!(target_os = "linux") }

	/// Get the app name; always `"VS Code"`.
	pub fn AppName(&self) -> String { "VS Code".to_string() }

	/// Get the app root from `VSCODE_APP_ROOT`; `None` when unset.
	pub fn AppRoot(&self) -> Option<String> {
		std::env::var("VSCODE_APP_ROOT").ok()
	}
}
