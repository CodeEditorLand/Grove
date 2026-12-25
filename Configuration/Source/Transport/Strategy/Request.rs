//! # Transport::Strategy::Request: request field helpers
//!
//! ## Contract
//!
//! - Declares `RequestCorrelationID` and `RequestMethod`: read the JSON
//!   correlation id and `method` fields used by the gRPC and IPC transports.
//! - `MUST NOT` define a helper in this file; each child owns one.
//!
//! ## Limits
//!
//! - Nothing at this level: declaration file; each child owns its helper.

pub mod RequestCorrelationID;

pub mod RequestMethod;
