//! # Host::Runtime::APIBridge::APIBridgeImpl::Methods::Dispatch::DispatchBuiltin::Env::CreateTelemetryLogger: dispatch `env.createTelemetryLogger`
//!
//! ## Contract
//!
//! - Handles the built-in arm for `env.createTelemetryLogger` in the original dispatch order;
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
				// A telemetry logger is a real object: a stable handle, the
				// extension that owns it and the sender configuration. The
				// logger's own `logUsage`/`logError`/`dispose` methods are
				// host-routed through the returned handle.
				let Options =
					args.first().cloned().unwrap_or(serde_json::Value::Null);

				let Target = format!(
					"env.createTelemetryLogger-{}",
					Hosted::Identity::UUID::Mint()
				);

				let Extra = serde_json::json!({
					"logError": true,
					"logUsage": true,
					"onDidChangeLogLevel": true,
					"options": Options,
					"owner": extension_id,
				});

				Ok(Bridge.Handle_Result(
					extension_id,
					method,
					&Target,
					Disposable::WithCallback(Box::new(|| {})),
					Extra,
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
