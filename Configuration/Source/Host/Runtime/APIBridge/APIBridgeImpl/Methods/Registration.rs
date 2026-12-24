//! # Host::Runtime::APIBridge::APIBridgeImpl::Methods::Registration: method registration
//!
//! ## Contract
//!
//! - Declares `GetMethods`, `RegisterBuiltinMethods`, `RegisterMethod` and
//!   `UnregisterMethod`.
//! - `MUST NOT` define a method in this file; each child owns one.
//!
//! ## Limits
//!
//! - Nothing at this level: declaration file; each child owns its method.

pub mod GetMethods;

pub mod RegisterBuiltinMethods;

pub mod RegisterMethod;

pub mod UnregisterMethod;
