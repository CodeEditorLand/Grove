//! # Build::CompileProtos: generate Grove protos into OUT_DIR

/// Generate the server and client into `OUT_DIR` from `Proto/Grove.proto`.
pub(super) fn Fn() -> anyhow::Result<()> {

	let manifest_dir = PathBuf::from(
		Hosted::Environment::Read::String("CARGO_MANIFEST_DIR")
			.ok_or(std::env::VarError::NotPresent)?,
	);

	let proto_dir = manifest_dir.join("Proto");

	let proto_file = proto_dir.join("Grove.proto");

	// `OUT_DIR`, not `Source/Protocol/Generated`. Generating into the source
	// tree put derived output where source is expected: the path had to be
	// gitignored to stay out of commits, and the file it produced was reached
	// by no `mod` at all, so every build ran tonic/prost codegen whose output
	// nothing compiles. `OUT_DIR` is per-crate build state, and a consumer
	// reaches it with `include!` - which is how `Vine` and `Air` do it.
	let out_dir = PathBuf::from(
		Hosted::Environment::Read::String("OUT_DIR")
			.ok_or(std::env::VarError::NotPresent)?,
	);

	// tonic-build 0.14 split the `configure()` → `Builder` → `compile_protos`
	// flow into `tonic-prost-build`. Same fluent surface (`build_server`,
	// `build_client`, `out_dir`, `compile_protos`) - just a different crate.
	tonic_prost_build::configure()
		.build_server(true)
		.build_client(true)
		.out_dir(&out_dir)
		.compile_protos(&[proto_file.as_path()], &[proto_dir.as_path()])?;

	// The trigger names the input, not the output directory: an output that
	// moves (OUT_DIR is per-build) cannot be a fingerprint, and the proto
	// already is one. `main` already declares the watch on `Grove.proto`.

	Ok(())
}

use std::path::PathBuf;
