//! # Host::Runtime::APIBridge::APIBridgeImpl::Methods::Registration: method registration
//!
//! ## Contract
//!
//! - Declares `GetMethods`, `RegisterBuiltinMethods`, `RegisterMethod` and
//!   `UnregisterMethod`.
//! - `BuiltinMethods` owns the typed built-in method rows projected by
//!   `RegisterBuiltinMethods`; no hand tuple table or per-method literal lives
//!   in this tree.
//! - `MUST NOT` define a method in this file; each child owns one.
//!
//! ## Limits
//!
//! - Nothing at this level: declaration file; each child owns its method.

pub mod BuiltinMethods;

pub mod GetMethods;

pub mod RegisterBuiltinMethods;

pub mod RegisterMethod;

pub mod UnregisterMethod;
