//! # VSCode::WindowSurface::Window::Methods::Messages::Status: Status methods
//!
//! ## Contract
//!
//! - Declares the children `CreateStatusBarItem`, `SetStatusBarMessage`; each
//!   leaf holds one single-method `impl Struct`.
//! - `MUST NOT` define a method in this file; each child owns one.
//!
//! ## Limits
//!
//! - Nothing at this level: declaration file; each category owns its methods.

pub mod CreateStatusBarItem;

pub mod SetStatusBarMessage;
