//! # VSCode::WorkspaceSurface::Workspace::Methods: workspace methods by category
//!
//! ## Contract
//!
//! - Declares the method categories `Construction`, `Content`, `Events`, `Path`
//!   and `State`; each leaf holds one single-method `impl Struct`.
//! - `MUST NOT` define a method in this file; each child owns one.
//!
//! ## Limits
//!
//! - Nothing at this level: declaration file; each category owns its methods.

pub mod Construction;

pub mod Content;

pub mod Events;

pub mod Path;

pub mod State;
