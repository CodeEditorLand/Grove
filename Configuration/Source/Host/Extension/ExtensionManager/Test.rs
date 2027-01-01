//! # Host::Extension::ExtensionManager::Test: manager tests
//!
//! ## Contract
//!
//! - Covers extension type/state equality, manager creation and default stats.
//! - `MUST NOT` ship: the module compiles only under `#[cfg(test)]`.
//!
//! ## Limits
//!
//! - No test here reads a real extension manifest from disk.

#[cfg(test)]
mod Test {
	#[test]
	fn test_extension_type() {
		assert_eq!(ExtensionType::WASM, ExtensionType::WASM);

		assert_eq!(ExtensionType::Native, ExtensionType::Native);

		assert_eq!(ExtensionType::JavaScript, ExtensionType::JavaScript);
	}

	#[test]
	fn test_extension_state() {
		assert_eq!(ExtensionState::Loaded, ExtensionState::Loaded);

		assert_eq!(ExtensionState::Activated, ExtensionState::Activated);

		assert_eq!(ExtensionState::Deactivated, ExtensionState::Deactivated);

		assert_eq!(ExtensionState::Error, ExtensionState::Error);
	}

	#[tokio::test]
	async fn test_extension_manager_creation() {
		assert_eq!(
			ExtensionManagerImpl::new(
				Arc::new(
					crate::WASM::Engine::Runtime::EngineRuntime::new(
						crate::WASM::Engine::Runtime::Contract::WASMConfig::WASMConfiguration::default(),
					)
					.await
					.unwrap(),
				),

				HostConfig::default()
			)
			.ListExtensions()
			.await
			.len(),

			0
		);
	}

	#[test]
	fn test_extension_stats_default() {
		let stats = ExtensionStatsRow::From_Body(
			String::from("Grove.ExtensionStats"),
			ExtensionStats::default(),
		);

		assert_eq!(stats.Body.total_loaded, 0);

		assert_eq!(stats.Body.total_activated, 0);
	}

	use std::sync::Arc;

	use crate::{
		Host::{
			Configuration::Config::ConfigurationConfiguration as HostConfig,
			Extension::ExtensionManager::{
				Contract::{
					ExtensionState::ContractExtensionState as ExtensionState,
					ExtensionStats::{
						ContractExtensionStats as ExtensionStats,
						ExtensionStatsRow,
					},
					ExtensionType::ContractExtensionType as ExtensionType,
				},
				ExtensionExtensionManager as ExtensionManagerImpl,
			},
		},
		WASM::Engine::Runtime::{
			Contract::WASMConfig::WASMConfiguration as WASMConfig,
			EngineRuntime as WASMRuntime,
		},
	};
}
