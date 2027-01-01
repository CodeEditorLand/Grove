//! # Host::Server::Methods::Loading: stage and load a wire extension manifest
//!
//! ## Contract
//!
//! - `Struct::LoadExtension(<ExtensionManifest>) -> Result<String>`: when
//!   `entry_point` names an existing path, load that path through the host.
//!   Otherwise require `metadata.identifier.id` and non-empty `binary_data`,
//!   stage `package.json` + `extension.wasm` in a fresh directory under the
//!   system temporary directory, and load that directory through the host.
//! - The staged `package.json` carries `name`, `publisher`, `version`,
//!   `displayName`, `description`, `activationEvents` and `main:
//!   "extension.wasm"` so `ExtensionManager` classifies the staged extension as
//!   `WASM` and extracts the same id.
//!
//! ## Limits
//!
//! - Staged directories are never deleted by the adapter.
//! - `contributes` is not projected into `package.json`; the proto carries
//!   plain strings rather than the structured contribution object.

impl HostServer {

	/// Load an extension from a wire manifest.
	pub(in crate::Host::Server) async fn LoadExtension(
		&self,

		manifest:&ExtensionManifest,
	) -> anyhow::Result<String> {
		let entry = manifest.entry_point.trim();

		if !entry.is_empty() {
			let path = std::path::PathBuf::from(entry);

			if path.exists() {
				return self.host.LoadExtension(&path).await;
			}
		}

		let metadata = manifest.metadata.as_ref().ok_or_else(|| {
			anyhow::anyhow!(
				"LoadExtension requires manifest.metadata when entry_point does not name an existing path"
			)
		})?;

		let identifier = metadata.identifier.as_ref().ok_or_else(|| {
			anyhow::anyhow!(
				"LoadExtension requires manifest.metadata.identifier"
			)
		})?;

		if identifier.id.trim().is_empty() {
			anyhow::bail!(
				"LoadExtension requires a non-empty metadata.identifier.id"
			);
		}

		if manifest.binary_data.is_empty() {
			anyhow::bail!(
				"LoadExtension requires binary_data when entry_point '{}' does not exist",

				entry
			);
		}

		let (publisher, name) = match identifier.id.split_once('.') {
			Some((publisher, name))

				if !publisher.is_empty() && !name.is_empty() =>
			{
				(publisher.to_string(), name.to_string())
			},

			_ => (String::from("grove"), identifier.id.clone()),
		};

		let version = if identifier.version.trim().is_empty() {
			"0.0.0".to_string()
		} else {
			identifier.version.clone()
		};

		let package = serde_json::json!({
			"activationEvents":metadata.activation_events.clone(),
			"description":metadata.description.clone(),
			"displayName":metadata.display_name.clone(),
			"main":"extension.wasm",
			"name":name,
			"publisher":publisher,
			"version":version,
		});

		let directory = std::env::temp_dir()
			.join(format!("grove-host-{}", Hosted::Identity::UUID::Mint()));

		tokio::fs::create_dir_all(&directory).await.with_context(|| {
			format!("failed to create staging directory {:?}", directory)
		})?;

		tokio::fs::write(directory.join("package.json"), package.to_string())
			.await
			.context("failed to write staged package.json")?;

		tokio::fs::write(
			directory.join("extension.wasm"),

			&manifest.binary_data,
		)
		.await
		.context("failed to write staged extension.wasm")?;

		dev_log!(
			"extensions",

			"Staged extension manifest and binary in {:?}",

			directory
		);

		self.host.LoadExtension(&directory).await
	}
}

use anyhow::Context;

use crate::{
	Host::Server::HostServer,
	Transport::Channel::gRPCTransport::Generated::ExtensionManifest,
	dev_log,
};
