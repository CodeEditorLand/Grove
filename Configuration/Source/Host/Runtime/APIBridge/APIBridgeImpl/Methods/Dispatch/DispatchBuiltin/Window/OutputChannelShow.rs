//! # Host::Runtime::APIBridge::APIBridgeImpl::Methods::Dispatch::DispatchBuiltin::Window::OutputChannelShow: dispatch `window.outputChannel.show`, `window.outputChannel.hide`, `window.outputChannel.clear`
//!
//! ## Contract
//!
//! - Handles the built-in arm for `window.outputChannel.show`, `window.outputChannel.hide`, `window.outputChannel.clear` in the original dispatch order;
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

				let Some((Kind, Name, ..)) = Bridge.Handle_Info(&Handle) else {
					return Err(anyhow::anyhow!(
						"{}: unknown output channel handle {}",
						method,
						Handle
					));
				};

				if Kind != "window.createOutputChannel" {
					return Err(anyhow::anyhow!(
						"{}: handle {} is a {}, not an output channel",
						method,
						Handle,
						Kind
					));
				}

				let Channel = API.window.CreateOutputChannel(Name);

				match method {
					"window.outputChannel.show" => Channel.show(),

					"window.outputChannel.hide" => Channel.hide(),

					_ => Channel.clear(),
				}

				Ok(serde_json::json!({
					"handle": Handle,
					"updated": true,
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
use crate::Host::Runtime::APIBridge::Arguments::Scalar::Arg_Str::Fn as Arg_Str;
