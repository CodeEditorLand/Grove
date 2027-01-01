//! # Binary::BinaryConfig: the binary configuration
//!
//! ## Contract
//!
//! - `BinaryConfiguration`: `name`, `version`, `verbose` and `debug` flags.
//! - `Struct::new() -> Self` / `Default`: builds the `grove` configuration with
//!   `CARGO_PKG_VERSION` and `debug` set from `cfg!(debug_assertions)`.
//! - `Struct::WithVerbose(<Flag>) -> Self` and `WithDebug(<Flag>) -> Self`: set
//!   the flag and return the config.
//!
//! ## Limits
//!
//! - Does not parse arguments, start the host or perform exit handling.
//! - Classification: internal binary configuration row;
//!   `BinaryConfigurationKind` binds the body and `BinaryConfigurationRow =
//!   Common::Notice::Container< BinaryConfigurationKind>` is the canonical
//!   Container row; body builders (`new`/`Default`/`WithVerbose`/`WithDebug`)
//!   remain on `BinaryConfiguration`.

pub mod Default;

pub mod New;

pub mod WithDebug;

pub mod WithVerbose;

/// Binary configuration
#[derive(Debug, Clone)]
pub struct BinaryConfiguration {
	/// Binary name
	pub name: String,

	/// Binary version
	pub version: String,

	/// Enable verbose output
	pub verbose: bool,

	/// Enable debug mode
	pub debug: bool,
}

// Kind subject for one Grove binary configuration row.
Common::Define_Notice_Kind!(
	BinaryConfigurationKind,
	"GroveBinaryConfiguration",
	BinaryConfiguration,
	Columns = ["name", "version", "verbose", "debug"]
);

/// Canonical Container row for one Grove binary configuration.
pub type BinaryConfigurationRow =
	Common::Notice::Container<BinaryConfigurationKind>;
