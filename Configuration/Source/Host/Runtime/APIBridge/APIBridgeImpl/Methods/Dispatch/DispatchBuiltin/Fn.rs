//! # Host::Runtime::APIBridge::APIBridgeImpl::Methods::Dispatch::DispatchBuiltin::Fn: guarded built-in dispatch entry
//!
//! ## Contract
//!
//! - `DispatchBuiltin(&self, extension_id, method, args) -> Result<serde_json::Value>`:
//!   records event subscriptions / provider registration through the original
//!   `IsEventMethod` / `IsProviderRegistration` guards, refuses a method outside
//!   the generated `BuiltinMethods` rows through `BuiltinMethods::Contains(method)`
//!   with the exact not-dispatched error, then finds the first typed `Table` entry
//!   whose ordered patterns contain `method` and awaits that one-arm leaf `Fn`.
//! - `MUST` preserve the original arm order through `Table::Const`; a method absent
//!   from the table takes the same not-dispatched error path as the guard.
//!
//! ## Limits
//!
//! - No arm body lives here; each arm is one leaf under its dispatch family.

impl APIBridgeAPIBridgeImpl {
	/// Dispatch one built-in method through the guarded typed table.
	pub(in crate::Host::Runtime::APIBridge) async fn DispatchBuiltin(
		&self,

		extension_id: &str,

		method: &str,

		args: &[serde_json::Value],
	) -> Result<serde_json::Value> {
		if Self::IsEventMethod(method) {
			self.RecordSubscription(extension_id, method);
		} else if Self::IsProviderRegistration(method) {
			let ID = Arg_Provider_ID(args, method);

			self.RecordProviderRegistration(extension_id, method, &ID);
		}

		if !BuiltinMethods::Contains(method) {
			return Err(anyhow::anyhow!(
				"Built-in API method is not dispatched: {}",
				method
			));
		}

		let Some(Entry) = super::Table::Const.iter().find(|Entry| {
			Entry.Patterns.iter().any(|Pattern| *Pattern == method)
		})
		else {
			return Err(anyhow::anyhow!(
				"Built-in API method is not dispatched: {}",
				method
			));
		};

		let Handler = Entry.Handler;

		Handler(self, extension_id, method, args).await
	}
}

use anyhow::Result;

use crate::Host::Runtime::APIBridge::{
	APIBridgeImpl::{
		APIBridgeAPIBridgeImpl,
		Methods::Registration::BuiltinMethods,
	},
	Arguments::Provider::Arg_Provider_ID::Fn as Arg_Provider_ID,
};
