//! # WASM::Bridge::EventDispatcher::Constants: default guest export names
//!
//! ## Contract
//!
//! - `DefaultEventExport::Const`: `on_event`.
//! - `DefaultRequestExport::Const`: `on_request`.
//!
//! ## Limits
//!
//! - Callers may override both with `WithExports`.

pub mod DefaultEventExport;

pub mod DefaultRequestExport;
