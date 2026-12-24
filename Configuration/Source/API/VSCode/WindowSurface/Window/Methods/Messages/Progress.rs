//! # VSCode::WindowSurface::Window::Methods::Messages::Progress: Progress methods
//!
//! ## Contract
//!
//! - Declares the children `EndProgress`, `ReportProgress`, `WithProgress`,
//!   `WithProgressAsync`; each leaf holds one single-method `impl Struct`.
//! - `MUST NOT` define a method in this file; each child owns one.
//!
//! ## Limits
//!
//! - Nothing at this level: declaration file; each category owns its methods.

pub mod EndProgress;

pub mod ReportProgress;

pub mod WithProgress;

pub mod WithProgressAsync;
