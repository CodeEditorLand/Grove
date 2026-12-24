//! # VSCode::WindowSurface::Window::Methods: Window methods by category
//!
//! ## Contract
//!
//! - Declares the children `Core`, `Documents`, `Events`, `Messages`,
//!   `Prompts`, `Registration`, `State`, `Surfaces`; each leaf holds one
//!   single-method `impl Struct`.
//! - `MUST NOT` define a method in this file; each child owns one.
//!
//! ## Limits
//!
//! - Nothing at this level: declaration file; each category owns its methods.

pub mod Core;

pub mod Documents;

pub mod Events;

pub mod Messages;

pub mod Prompts;

pub mod Registration;

pub mod State;

pub mod Surfaces;
