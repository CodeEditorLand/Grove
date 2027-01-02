//! # Host::Runtime::APIBridge::APIBridgeImpl::Methods::Dispatch::DispatchBuiltin::Languages::CreateLanguageStatusItem: dispatch `languages.createLanguageStatusItem`
//!
//! ## Contract
//!
//! - Handles the built-in arm for `languages.createLanguageStatusItem` in the original dispatch order;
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

				let Selector = Arg_Selector(args, 1);

				let Disposable =
					API.languages.CreateLanguageStatusItem(&ID, &Selector);

				Ok(Bridge.Handle_Result(
					extension_id,
					method,
					&ID,
					Disposable,
					serde_json::json!({}),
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
use crate::Host::Runtime::APIBridge::Arguments::Scalar::Arg_Str::Fn as Arg_Str;
use crate::API::VSCode::Contract::Disposable::ContractDisposable as Disposable;
