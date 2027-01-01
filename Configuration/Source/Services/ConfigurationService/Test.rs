//! # Services::ConfigurationService::Test: service tests
//!
//! ## Contract
//!
//! - Covers basic set/get, default reads, scoped reads and scope variants.
//! - `MUST NOT` ship: the module compiles only under `#[cfg(test)]`.
//!
//! ## Limits
//!
//! - No test here talks to a live Mountain host.

#[cfg(test)]
mod Test {
	#[tokio::test]
	async fn test_configuration_service_basic() {
		let service = ConfigurationServiceImpl::new(None);

		let _:anyhow::Result<()> = service.start().await;

		// Test setting and getting
		let _:anyhow::Result<()> = service
			.set(
				"test.key".to_string(),

				serde_json::json!("test-value"),

				ConfigurationScope::Global,
			)
			.await;

		assert_eq!(
			service.get("test.key").await,

			Some(serde_json::json!("test-value"))
		);

		let _:anyhow::Result<()> = service.stop().await;
	}

	#[tokio::test]
	async fn test_get_with_default() {
		let default = serde_json::json!("default-value");

		assert_eq!(
			ConfigurationServiceImpl::new(None)
				.GetWithDefault("nonexistent.key", default.clone())
				.await,

			default
		);
	}

	#[tokio::test]
	async fn test_get_all_in_scope() {
		let service = ConfigurationServiceImpl::new(None);

		let _:anyhow::Result<()> = service
			.set(
				"key1".to_string(),

				serde_json::json!("value1"),

				ConfigurationScope::Global,
			)
			.await;

		let _:anyhow::Result<()> = service
			.set(
				"key2".to_string(),

				serde_json::json!("value2"),

				ConfigurationScope::Workspace,
			)
			.await;

		let global_values =
			service.GetAllInScope(ConfigurationScope::Global).await;

		assert_eq!(global_values.len(), 1);

		assert_eq!(
			global_values.get("key1"),

			Some(&serde_json::json!("value1"))
		);
	}

	#[test]
	fn test_configuration_scope() {
		let global = ConfigurationScope::Global;

		assert_eq!(global, ConfigurationScope::Global);

		assert_ne!(global, ConfigurationScope::Workspace);

		assert_ne!(global, ConfigurationScope::Extension);
	}

	use crate::Services::{
		ConfigurationService::{
			Contract::ConfigurationScope::ContractConfigurationScope as ConfigurationScope,
			ServicesConfigurationService as ConfigurationServiceImpl,
		},
		Service::ServicesService as Service,
	};
}
