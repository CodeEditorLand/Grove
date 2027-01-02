//! # Host::Runtime::APIBridge::APIBridgeImpl::Methods::Dispatch::DispatchBuiltin::Languages::RegisterCompletionItemProvider: dispatch `languages.registerCompletionItemProvider`
//!
//! ## Contract
//!
//! - Handles the built-in arm for `languages.registerCompletionItemProvider` in the original dispatch order;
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
				let Selector = Arg_Selector(args, 0);

				let mut TriggerCharacters = Vec::new();

				for Index in 2..args.len() {
					TriggerCharacters.extend(Arg_Strings(args, Index));
				}

				Ok(Bridge.Provider_Handle(
					extension_id,
					method,
					args,
					API.languages
						.RegisterCompletionItemProvider(
							Selector,
							EmptyCompletionProvider,
							Some(TriggerCharacters),
						)
						.await
						.map_err(|e| anyhow::anyhow!("{}", e))?,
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
use crate::Host::Runtime::APIBridge::Arguments::Document::Arg_Selector::Fn as Arg_Selector;
use crate::Host::Runtime::APIBridge::Arguments::Scalar::Arg_Strings::Fn as Arg_Strings;
use crate::Host::Runtime::APIBridge::Session::EmptyCompletionProvider::SessionEmptyCompletionProvider as EmptyCompletionProvider;
