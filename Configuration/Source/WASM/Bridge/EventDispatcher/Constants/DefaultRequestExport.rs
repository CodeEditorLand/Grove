//! # WASM::Bridge::EventDispatcher::Constants::DefaultRequestExport: request export name
//!
//! ## Contract
//!
//! - `Const`: `on_request`.
//!
//! ## Limits
//!
//! - Default only; `WithExports` can override it.

/// Default export name for host-to-guest request/response callbacks.
pub const Const: &str = "on_request";
