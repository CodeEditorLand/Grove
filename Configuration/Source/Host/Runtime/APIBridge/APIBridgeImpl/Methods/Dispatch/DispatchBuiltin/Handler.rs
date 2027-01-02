//! # Host::Runtime::APIBridge::APIBridgeImpl::Methods::Dispatch::DispatchBuiltin::Handler: boxed async handler shape for one dispatch arm
//!
//! ## Contract
//!
//! - `Type = for<'a> fn(&'a APIBridgeAPIBridgeImpl, &'a str, &'a str, &'a [Value]) ->
//!   Pin<Box<dyn Future<Output = Result<Value>> + 'a>>`: the shared signature of
//!   every one-arm leaf `Fn`, so `Table` stores each arm handler without a
//!   second wrapper type.
//!
//! ## Limits
//!
//! - Type alias only; no dispatch logic.

/// Boxed async handler shape for one one-arm dispatch leaf.
pub(in crate::Host::Runtime::APIBridge) type Type = for<'a> fn(
	&'a APIBridgeAPIBridgeImpl,

	&'a str,

	&'a str,

	&'a [serde_json::Value],
) -> std::pin::Pin<
	Box<dyn std::future::Future<Output = Result<serde_json::Value>> + 'a>,
>;

use anyhow::Result;

use crate::Host::Runtime::APIBridge::APIBridgeImpl::APIBridgeAPIBridgeImpl;
