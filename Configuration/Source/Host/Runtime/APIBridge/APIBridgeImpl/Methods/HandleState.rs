//! # Host::Runtime::APIBridge::APIBridgeImpl::Methods::HandleState: handle state helpers
//!
//! ## Contract
//!
//! - Declares `Event_Handle`, `Handle_State_Get`, `Handle_State_Update` and
//!   `Provider_Handle`.
//! - `MUST NOT` define a method in this file; each child owns one.
//!
//! ## Limits
//!
//! - Nothing at this level: declaration file; each child owns its method.

pub mod Event_Handle;

pub mod Handle_State_Get;

pub mod Handle_State_Update;

pub mod Provider_Handle;
