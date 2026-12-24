//! # VSCode::CommandSurface::DebugNamespace::Methods::Breakpoints: Breakpoints methods
//!
//! ## Contract
//!
//! - Declares the children `AddBreakpoints`, `Breakpoint_Key`, `Breakpoints`,
//!   `LocalBreakpoints`, `RemoveBreakpoints`, `RemoveLocalBreakpoints`,
//!   `StoreBreakpoints`; each leaf holds one single-method `impl Struct`.
//! - `MUST NOT` define a method in this file; each child owns one.
//!
//! ## Limits
//!
//! - Nothing at this level: declaration file; each category owns its methods.

pub mod AddBreakpoints;

pub mod Breakpoint_Key;

pub mod Breakpoints;

pub mod LocalBreakpoints;

pub mod RemoveBreakpoints;

pub mod RemoveLocalBreakpoints;

pub mod StoreBreakpoints;
