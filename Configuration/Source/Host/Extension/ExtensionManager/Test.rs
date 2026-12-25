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
					crate::WASM::Engine::Runtime::Struct::new(
						crate::WASM::Engine::Runtime::Contract::WASMConfig::Struct::default(),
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
		let stats = ExtensionStats::default();

		assert_eq!(stats.total_loaded, 0);

		assert_eq!(stats.total_activated, 0);
	}

	use std::sync::Arc;

	use crate::{
		Host::{
			Configuration::Config::Struct as HostConfig,
			Extension::ExtensionManager::{
				Contract::{
					ExtensionState::Enum as ExtensionState,
					ExtensionStats::Struct as ExtensionStats,
					ExtensionType::Enum as ExtensionType,
				},
				Struct as ExtensionManagerImpl,
			},
		},
		WASM::Engine::Runtime::{
			Contract::WASMConfig::Struct as WASMConfig,
			Struct as WASMRuntime,
		},
	};
}
