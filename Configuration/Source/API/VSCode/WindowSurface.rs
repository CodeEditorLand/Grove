//! # API::VSCode::WindowSurface: the `vscode.window` surface and its siblings
//!
//! ## Contract
//!
//! - Declares the window-surface children: `Window`, `OutputChannel`,
//!   `TerminalNamespace`, `WebviewNamespace` and `ChatNamespace`.
//! - `MUST NOT` define a facade type in this file; each child owns its
//!   definition.
//!
//! ## Limits
//!
//! - Nothing at this level: declaration file; each child owns its surface
//!   contract and refusals.

pub mod ChatNamespace;

pub mod OutputChannel;

pub mod TerminalNamespace;

pub mod WebviewNamespace;

pub mod Window;
