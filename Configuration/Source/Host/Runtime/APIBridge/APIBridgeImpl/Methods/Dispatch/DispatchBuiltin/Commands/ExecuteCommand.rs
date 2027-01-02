//! # Host::Runtime::APIBridge::APIBridgeImpl::Methods::Dispatch::DispatchBuiltin::Commands::ExecuteCommand: dispatch `commands.executeCommand`
//!
//! ## Contract
//!
//! - Handles the built-in arm for `commands.executeCommand` in the original dispatch order;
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
				let ID = Arg_Str(args, 0, method)?;

				let CommandArgs = if args.len() > 1 {
					args[1..].to_vec()
				} else {
					Vec::new()
				};

				let Provider = if Bridge.command_registrations.contains_key(&ID) {
					Some("commands.registerCommand")
				} else if Bridge
					.text_editor_command_registrations
					.contains_key(&ID)
				{
					Some("commands.registerTextEditorCommand")
				} else {
					None
				};

				if let Some(Provider) = Provider {
					if let Some(Value) = Bridge
						.InvokeProviderCallback(
							Provider,
							&ID,
							"execute",
							serde_json::json!(CommandArgs.clone()),
						)
						.await?
					{
						return Ok(Value);
					}
				}

				Ok({
					let Eliminated: serde_json::Value = API
						.commands
						.ExecuteCommand(ID, CommandArgs)
						.await
						.map_err(|e| anyhow::anyhow!("{}", e))?;

					Eliminated
				})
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
