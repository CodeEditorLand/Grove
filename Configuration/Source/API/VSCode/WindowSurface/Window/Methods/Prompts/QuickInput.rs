//! # VSCode::WindowSurface::Window::Methods::Prompts::QuickInput: QuickInput methods
//!
//! ## Contract
//!
//! - Declares the children `ShowInputBox`, `ShowInputBoxWithOptions`,
//!   `ShowQuickPick`, `ShowQuickPickItems`, `ShowWorkspaceFolderPick`; each
//!   leaf holds one single-method `impl Struct`.
//! - `MUST NOT` define a method in this file; each child owns one.
//!
//! ## Limits
//!
//! - Nothing at this level: declaration file; each category owns its methods.

pub mod ShowInputBox;

pub mod ShowInputBoxWithOptions;

pub mod ShowQuickPick;

pub mod ShowQuickPickItems;

pub mod ShowWorkspaceFolderPick;
