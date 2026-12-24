//! # VSCode::ExtensionSurface::Environment::Methods::Clipboard: Clipboard methods
//!
//! ## Contract
//!
//! - Declares the children `ClipboardReadText`, `ClipboardWriteText`,
//!   `ReadClipboardText`, `WriteClipboardText`; each leaf holds one
//!   single-method `impl Struct`.
//! - `MUST NOT` define a method in this file; each child owns one.
//!
//! ## Limits
//!
//! - Nothing at this level: declaration file; each category owns its methods.

pub mod ClipboardReadText;

pub mod ClipboardWriteText;

pub mod ReadClipboardText;

pub mod WriteClipboardText;
