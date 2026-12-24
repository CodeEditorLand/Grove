//! # VSCode::WorkspaceSurface::WorkspaceConfiguration::Test: configuration tests
//!
//! ## Contract
//!
//! - Covers `update` cache invalidation, `Invalidate` full/bare keys and
//!   `update` without a transport.
//! - `MUST NOT` ship: the module compiles only under `#[cfg(test)]`.
//!
//! ## Limits
//!
//! - No test here talks to a live Mountain host.

#[cfg(test)]
mod Test {
	use std::sync::Arc;

	use crate::Transport::{
		Channel::IPCTransport::Struct as IPCTransport,
		Strategy::Transport::Enum as Transport,
	};

	use crate::API::VSCode::WorkspaceSurface::WorkspaceConfiguration::Struct as WorkspaceConfiguration;
	use crate::Transport::{
		Channel::IPCTransport::Struct as IPCTransport,
		Strategy::Transport::Enum as Transport,
	};

	/// Build a configuration with a wired but disconnected IPC transport.
	fn Disconnected(section:Option<String>) -> WorkspaceConfiguration {
		WorkspaceConfiguration::NewWithTransport(
			section,
			Arc::new(Transport::IPC(IPCTransport::New().unwrap())),
		)
	}

	/// `update` drops the cached section-qualified key so `get` and `has` stop
	/// serving the stale value.
	#[tokio::test]
	async fn test_update_invalidates_cached_key() {
		let Config = Disconnected(Some("editor".to_string()));

		Config.Prime("fontSize".to_string(), serde_json::json!(14));

		assert_eq!(Config.get::<u32>("fontSize".to_string()).unwrap(), 14);

		assert!(Config.has("fontSize".to_string()));

		Config
			.update("fontSize".to_string(), serde_json::json!(16))
			.await
			.unwrap();

		assert!(!Config.has("fontSize".to_string()));

		assert!(Config.get::<u32>("fontSize".to_string()).is_err());
	}

	/// `Invalidate` removes both the section-qualified and the bare key.
	#[test]
	fn test_invalidate_removes_full_and_bare_keys() {
		let Config = WorkspaceConfiguration::new(Some("editor".to_string()));

		Config.Prime("tabSize".to_string(), serde_json::json!(2));

		{
			let mut Cache = Config.cache.write().unwrap();

			let _ = Cache.insert("tabSize".to_string(), serde_json::json!(4));
		}

		assert!(Config.has("tabSize".to_string()));

		Config.Invalidate("tabSize");

		assert!(!Config.has("tabSize".to_string()));

		assert!(Config.get::<u32>("tabSize".to_string()).is_err());
	}

	/// `update` without a transport errors and leaves the cache untouched.
	#[tokio::test]
	async fn test_update_without_transport_keeps_cache() {
		let Config = WorkspaceConfiguration::new(Some("editor".to_string()));

		Config.Prime("fontSize".to_string(), serde_json::json!(14));

		let Err(Error) =
			Config.update("fontSize".to_string(), serde_json::json!(16)).await
		else {
			panic!("update without transport must fail");
		};

		assert!(Error.contains("No transport wired"));

		assert_eq!(Config.get::<u32>("fontSize".to_string()).unwrap(), 14);
	}
}
