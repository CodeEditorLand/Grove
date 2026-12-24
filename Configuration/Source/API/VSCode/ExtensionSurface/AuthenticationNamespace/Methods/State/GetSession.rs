//! # API::VSCode::ExtensionSurface::AuthenticationNamespace::Methods::State::GetSession: Get a session for `ProviderID` and `Scopes`
//!
//! ## Contract
//!
//! - Get a session for `ProviderID` and `Scopes`.
//!
//! ## Limits
//!
//! - See the item contract below for details.

use crate::API::VSCode::ExtensionSurface::AuthenticationNamespace::Struct;

use std::sync::Arc;

use serde_json;

use crate::API::VSCode::Contract::{Disposable::Struct as Disposable, ProviderStore::Struct as ProviderStore};
use crate::{Transport::Strategy::Transport::Enum as Transport, dev_log};

impl Struct {
	/// Get a session for `ProviderID` and `Scopes`.
	pub async fn GetSession(
		&self,

		ProviderID:&str,

		Scopes:Vec<String>,
	) -> Result<Option<serde_json::Value>, String> {
		match self
			.Request(
				"authentication:getSession",
				serde_json::json!({
					"providerId": ProviderID,
					"scopes": Scopes,
				}),
			)
			.await?
		{
			serde_json::Value::Null => Ok(None),

			Value => Ok(Some(Value)),
		}
	}
}
