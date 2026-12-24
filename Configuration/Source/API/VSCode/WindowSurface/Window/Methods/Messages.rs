//! # VSCode::WindowSurface::Window::Methods::Messages: Messages methods
//!
//! ## Contract
//!
//! - Declares the children `Notifications`, `Progress`, `Status`; each leaf
//!   holds one single-method `impl Struct`.
//! - `MUST NOT` define a method in this file; each child owns one.
//!
//! ## Limits
//!
//! - Nothing at this level: declaration file; each category owns its methods.

pub mod Notifications;

pub mod Progress;

pub mod Status;
