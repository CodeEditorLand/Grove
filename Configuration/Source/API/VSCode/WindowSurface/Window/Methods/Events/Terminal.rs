//! # VSCode::WindowSurface::Window::Methods::Events::Terminal: Terminal methods
//!
//! ## Contract
//!
//! - Declares the children `OnDidChangeActiveTerminal`,
//!   `OnDidChangeTerminalShellIntegration`, `OnDidChangeTerminalState`,
//!   `OnDidCloseTerminal`, `OnDidEndTerminalShellExecution`,
//!   `OnDidOpenTerminal`, `OnDidStartTerminalShellExecution`; each leaf holds
//!   one single-method `impl Struct`.
//! - `MUST NOT` define a method in this file; each child owns one.
//!
//! ## Limits
//!
//! - Nothing at this level: declaration file; each category owns its methods.

pub mod OnDidChangeActiveTerminal;

pub mod OnDidChangeTerminalShellIntegration;

pub mod OnDidChangeTerminalState;

pub mod OnDidCloseTerminal;

pub mod OnDidEndTerminalShellExecution;

pub mod OnDidOpenTerminal;

pub mod OnDidStartTerminalShellExecution;
