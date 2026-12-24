//! # Host::Runtime::APIBridge::Contract: the bridge's request, response and stats types
//!
//! ## Contract
//!
//! - Declares `APIHandler`, `APICall`, `APICallRequest`, `APICallResponse`,
//!   `APIMethodInfo` and `APIStats`.
//! - `MUST NOT` define a type in this file; each child owns its contract.
//!
//! ## Limits
//!
//! - Nothing at this level: declaration file; each child owns its type.

pub mod APICall;

pub mod APICallRequest;

pub mod APICallResponse;

pub mod APIHandler;

pub mod APIMethodInfo;

pub mod APIStats;
