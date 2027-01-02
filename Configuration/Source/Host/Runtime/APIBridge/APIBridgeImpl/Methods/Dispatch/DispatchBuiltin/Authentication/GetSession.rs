//! # Host::Runtime::APIBridge::APIBridgeImpl::Methods::Dispatch::DispatchBuiltin::Authentication::GetSession: dispatch `authentication.getSession`
//!
//! ## Contract
//!
//! - Handles the built-in arm for `authentication.getSession` in the original dispatch order;
//!   `DispatchBuiltin::Table` routes exactly these patterns to this leaf.
//!
//! ## Limits
//!
//! - One arm leaf only; pattern lookup and ordering live in `DispatchBuiltin::Table`.

/// Dispatch this built-in arm; returns the arm's original `Result<serde_json::Value>`.
pub(in crate::Host::Runtime::APIBridge) fn Fn<'a>(
	Bridge: &'a APIBridgeAPIBridgeImpl,

	extension_id: &'a str,

	method: &'a str,

	args: &'a [serde_json::Value],
) -> std::pin::Pin<
	Box<dyn std::future::Future<Output = Result<serde_json::Value>> + 'a>,
> {
	let Future: std::pin::Pin<
		Box<dyn std::future::Future<Output = Result<serde_json::Value>> + 'a>,
	> = Box::pin(async move {
		let Outcome: Result<serde_json::Value> = async move {
			let API = &Bridge.api;
			{
				Ok(serde_json::json!(
					API.authentication
						.GetSession(
							&Arg_Str(args, 0, method)?,
							Arg_Strings(args, 1)
						)
						.await
						.map_err(|e| anyhow::anyhow!("{}", e))?
				))
			}
		}
		.await;

		Outcome
	});

	Future
}

use anyhow::Result;

use crate::Host::Runtime::APIBridge::APIBridgeImpl::APIBridgeAPIBridgeImpl;
use crate::Host::Runtime::APIBridge::Arguments::Scalar::Arg_Str::Fn as Arg_Str;
use crate::Host::Runtime::APIBridge::Arguments::Scalar::Arg_Strings::Fn as Arg_Strings;
