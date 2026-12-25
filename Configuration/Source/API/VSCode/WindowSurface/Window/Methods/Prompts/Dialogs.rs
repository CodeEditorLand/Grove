//! # VSCode::WindowSurface::Window::Methods::Prompts::Dialogs: Dialogs methods
//!
//! ## Contract
//!
//! - Declares the children `ShowOpenDialog`, `ShowSaveDialog`; each leaf holds
//!   one single-method `impl Struct`.
//! - `MUST NOT` define a method in this file; each child owns one.
//!
//! ## Limits
//!
//! - Nothing at this level: declaration file; each category owns its methods.

pub mod ShowOpenDialog;

pub mod ShowSaveDialog;
