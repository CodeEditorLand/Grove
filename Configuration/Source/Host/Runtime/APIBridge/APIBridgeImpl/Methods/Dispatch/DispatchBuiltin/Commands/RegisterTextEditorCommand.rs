//! # Host::Runtime::APIBridge::APIBridgeImpl::Methods::Dispatch::DispatchBuiltin::Commands::RegisterTextEditorCommand: dispatch `commands.registerTextEditorCommand`
//!
//! ## Contract
//!
//! - Handles the built-in arm for `commands.registerTextEditorCommand` in the original dispatch order;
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

				let mut Owners = Bridge
					.text_editor_command_registrations
					.get_cloned(&ID)
					.unwrap_or_default();

				if !Owners.iter().any(|Owner| Owner.as_str() == extension_id) {
					Owners.push(extension_id.to_string());

					let _ = Bridge
						.text_editor_command_registrations
						.insert(ID.clone(), Owners);
				}

				let _ = API
					.commands
					.RegisterHostTextEditorCommand(ID.clone())
					.map_err(|e| anyhow::anyhow!("{}", e))?;

				Ok(Bridge.Handle_Result(
					extension_id,
					method,
					&ID,
					Disposable::new(),
					serde_json::json!({ "id": ID.clone() }),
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
use crate::API::VSCode::Contract::Disposable::ContractDisposable as Disposable;
