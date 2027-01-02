//! # Host::Runtime::APIBridge::APIBridgeImpl::Methods::Dispatch::DispatchBuiltin::Languages::CreateDiagnosticCollection: dispatch `languages.createDiagnosticCollection`
//!
//! ## Contract
//!
//! - Handles the built-in arm for `languages.createDiagnosticCollection` in the original dispatch order;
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
				let Name = args
					.first()
					.and_then(serde_json::Value::as_str)
					.map(String::from);

				let Collection =
					API.languages.CreateDiagnosticCollection(Name.clone());

				let CollectionForDispose = Collection.clone();

				let Disposable =
					Disposable::WithCallback(Box::new(move || {
						CollectionForDispose.dispose();
					}));

				let Target = Name.clone().unwrap_or_else(|| {
					format!("diagnostics-{}", Hosted::Identity::UUID::Mint())
				});

				Ok(Bridge.Handle_Result(
					extension_id,
					method,
					&Target,
					Disposable,
					serde_json::json!({ "name": Name }),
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
use crate::API::VSCode::Contract::Disposable::ContractDisposable as Disposable;
