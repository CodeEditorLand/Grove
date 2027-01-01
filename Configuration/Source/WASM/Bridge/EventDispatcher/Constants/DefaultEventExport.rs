//! # WASM::Bridge::EventDispatcher::Constants::DefaultEventExport: event export name
//!
//! ## Contract
//!
//! - `Const`: `on_event`.
//!
//! ## Limits
//!
//! - Default only; `WithExports` can override it.

/// Default export name for host-to-guest event notifications.
pub const Const: &str = "on_event";
