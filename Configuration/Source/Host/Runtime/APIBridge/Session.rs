//! # Host::Runtime::APIBridge::Session: bridge session and handle types
//!
//! ## Contract
//!
//! - Declares `APIContext`, `BridgeHandle`, `EmptyCompletionProvider` and
//!   `Selection`.
//! - `MUST NOT` define a type in this file; each child owns its contract.
//!
//! ## Limits
//!
//! - Nothing at this level: declaration file; each child owns its item.

pub mod APIContext;

pub mod BridgeHandle;

pub mod EmptyCompletionProvider;

pub mod Selection;
