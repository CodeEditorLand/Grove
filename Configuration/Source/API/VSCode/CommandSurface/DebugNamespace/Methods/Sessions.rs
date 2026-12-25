//! # VSCode::CommandSurface::DebugNamespace::Methods::Sessions: Sessions methods
//!
//! ## Contract
//!
//! - Declares the children `ActiveDebugConsole`, `ActiveDebugSession`,
//!   `ActiveStackItem`, `AsDebugSourceURI`, `StartDebugging`, `StopDebugging`;
//!   each leaf holds one single-method `impl Struct`.
//! - `MUST NOT` define a method in this file; each child owns one.
//!
//! ## Limits
//!
//! - Nothing at this level: declaration file; each category owns its methods.

pub mod ActiveDebugConsole;

pub mod ActiveDebugSession;

pub mod ActiveStackItem;

pub mod AsDebugSourceURI;

pub mod StartDebugging;

pub mod StopDebugging;
