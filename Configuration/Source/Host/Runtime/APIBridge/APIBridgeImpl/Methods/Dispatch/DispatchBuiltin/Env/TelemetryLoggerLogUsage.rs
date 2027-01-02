//! # Host::Runtime::APIBridge::APIBridgeImpl::Methods::Dispatch::DispatchBuiltin::Env::TelemetryLoggerLogUsage: dispatch `env.telemetryLogger.logUsage`, `env.telemetryLogger.logError`
//!
//! ## Contract
//!
//! - Handles the built-in arm for `env.telemetryLogger.logUsage`, `env.telemetryLogger.logError` in the original dispatch order;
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
				let Handle = Arg_Str(args, 0, method)?;

				let EventName = Arg_Str(args, 1, method)?;

				let Data =
					args.get(2).cloned().unwrap_or(serde_json::Value::Null);

				let Kind = if method.ends_with("logError") {
					"error"
				} else {
					"usage"
				};

				if let Ok(mut Events) = Bridge.telemetry_events.lock() {
					Events.push(serde_json::json!({
						"data": Data,
						"eventName": EventName,
						"handle": Handle,
						"kind": Kind,
						"timestamp": Hosted::Time::Now_Millis::Fn(),
					}));
				}

				Ok(serde_json::json!({
					"handle": Handle,
					"recorded": true,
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
