//! # Host::Runtime::APIBridge::APIBridgeImpl::Methods::Dispatch::DispatchBuiltin::Languages::DiagnosticCollectionSet: dispatch `languages.diagnosticCollection.set`
//!
//! ## Contract
//!
//! - Handles the built-in arm for `languages.diagnosticCollection.set` in the original dispatch order;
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
				let Handle = Arg_Str(args, 0, method)?;

				let URI = Arg_URI(args, 1, method)?;

				let Diagnostics = Arg_Array(args, 2);

				let Some((Kind, Name, ..)) = Bridge.Handle_Info(&Handle) else {
					return Err(anyhow::anyhow!(
						"{}: unknown diagnostic collection handle {}",
						method,
						Handle
					));
				};

				if Kind != "languages.createDiagnosticCollection" {
					return Err(anyhow::anyhow!(
						"{}: handle {} is a {}, not a diagnostic collection",
						method,
						Handle,
						Kind
					));
				}

				API.languages
					.CreateDiagnosticCollection(Some(Name))
					.SetRaw(URI, Diagnostics);

				Ok(serde_json::json!({ "handle": Handle, "updated": true }))
			}
		}
		.await;

		Outcome
	});

	Future
}

use anyhow::Result;

use crate::Host::Runtime::APIBridge::APIBridgeImpl::APIBridgeAPIBridgeImpl;
use crate::Host::Runtime::APIBridge::Arguments::Document::Arg_Array::Fn as Arg_Array;
use crate::Host::Runtime::APIBridge::Arguments::Scalar::Arg_Str::Fn as Arg_Str;
use crate::Host::Runtime::APIBridge::Arguments::Scalar::Arg_URI::Fn as Arg_URI;
