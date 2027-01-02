//! # Host::Runtime::APIBridge::APIBridgeImpl::Methods::Dispatch::DispatchBuiltin::Api::Dispose: dispatch `api.dispose`
//!
//! ## Contract
//!
//! - Handles the built-in arm for `api.dispose` in the original dispatch order;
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
			{
				let Handles = Arg_Handles(args);

				if Handles.is_empty() {
					return Err(anyhow::anyhow!(
						"api.dispose needs a handle string, object or array"
					));
				}

				let mut Disposed = Vec::new();

				for Handle in Handles {
					if Bridge.DisposeHandle(&Handle) {
						Disposed.push(Handle);
					}
				}

				Ok(serde_json::json!({
					"disposed": Disposed,
				}))
			}
		}
		.await;

		Outcome
	});

	Future
}

use anyhow::Result;

use crate::Host::Runtime::APIBridge::APIBridgeImpl::APIBridgeAPIBridgeImpl;
use crate::Host::Runtime::APIBridge::Arguments::Document::Arg_Handles::Fn as Arg_Handles;
