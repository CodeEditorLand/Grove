//! # VSCode::WindowSurface::Window::Methods::Messages::Notifications: Notifications methods
//!
//! ## Contract
//!
//! - Declares the children `ShowErrorMessage`, `ShowInformationMessage`,
//!   `ShowMessage`, `ShowWarningMessage`; each leaf holds one single-method
//!   `impl Struct`.
//! - `MUST NOT` define a method in this file; each child owns one.
//!
//! ## Limits
//!
//! - Nothing at this level: declaration file; each category owns its methods.

pub mod ShowErrorMessage;

pub mod ShowInformationMessage;

pub mod ShowMessage;

pub mod ShowWarningMessage;
