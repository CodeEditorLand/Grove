//! # Grove::Build: compile Grove protos and configure the WASM build
//!
//! ## Contract
//!
//! - `main() -> Result<(), anyhow::Error>`: emits `VERGEN_*` directives,
//!   watches `Proto/Grove.proto` and `Proto/`, compiles protos when the target
//!   is not WASM and the `grpc` feature is enabled, and applies WASM linker
//!   flags.
//! - `CompileProtos() -> Result<(), anyhow::Error>`: generates the server and
//!   client into `OUT_DIR` from `Proto/Grove.proto`.
//! - `ConfigureWASMBuild(<Directives>, <IsWasm>)`: adds `wasm32` and
//!   `web_sys_unstable_apis` cfg flags when the target is WASM.
//! - `MUST` skip proto compilation for WASM or without the `grpc` feature,
//!   emitting a warning directive instead.
//! - Refuses a proto or toolchain failure, or an unreadable manifest or
//!   environment variable, when the call returns an error (mechanism:
//!   `anyhow::Result` from `main` and `CompileProtos`).
//!
//! ## Limits
//!
//! - Does not write generated code into the source tree; it is build state in
//!   `OUT_DIR` reached by a consumer's `include!`.
//! - The `VERGEN_*` values describe the build environment, not the proto
//!   schema.

#![cfg_attr(not(debug_assertions), windows_subsystem = "windows")]
#![allow(
	non_snake_case,
	non_camel_case_types,
	non_upper_case_globals,
	dead_code,
	unused_imports,
	unused_variables,
	unused_assignments,
	unused_mut,
	clippy::single_match,
	clippy::collapsible_match,
	clippy::match_like_matches_macro,
	clippy::needless_match,
	clippy::question_mark,
	clippy::tabs_in_doc_comments,
	clippy::unnecessary_lazy_evaluations
)]

use std::{env, path::PathBuf};

use Compositional::Build::Build;

#[macro_use]
#[path = "Source/Template.rs"]
mod Template;

fn main() -> anyhow::Result<()> {
	// vergen 9 replaced the 8.x `EmitBuilder` facade with per-domain builders
	// (`BuildBuilder`, `CargoBuilder`, `RustcBuilder`) fed into a shared
	// `Emitter`. Same `VERGEN_*` env vars are emitted so downstream
	// `env!("VERGEN_...")` reads in Grove continue to work unchanged.
	let BuildInstructions = vergen::Build::all_build();

	let CargoInstructions = vergen::Cargo::all_cargo();

	let RustcInstructions = vergen::Rustc::all_rustc();

	let mut Emitter = vergen::Emitter::default();

	Emitter
		.add_instructions(&BuildInstructions)?
		.add_instructions(&CargoInstructions)?
		.add_instructions(&RustcInstructions)?;

	let mut Buffer = Vec::new();

	Emitter.emit_to(&mut Buffer)?;

	let mut Directives = Build::Parse(&String::from_utf8_lossy(&Buffer))
		.map_err(|Each| anyhow::anyhow!("{Each}"))?;

	let manifest_dir = PathBuf::from(env::var("CARGO_MANIFEST_DIR")?);

	Maintain::Identity::Emit::Fn(&mut Directives, &manifest_dir)
		.map_err(|Each| anyhow::anyhow!("{Each}"))?;

	let proto_dir = manifest_dir.join("Proto");

	Directives.Watch(&proto_dir.join("Grove.proto").display().to_string());
	Directives.Watch(&proto_dir.display().to_string());

	// Detect if we're building for WASM
	let is_wasm = G!(env::var("CARGO_CFG_TARGET_ARCH") |> Default) == "wasm32";

	// Check if grpc feature is enabled
	let grpc_enabled = env::var("CARGO_FEATURE_GRPC").is_ok();

	if !is_wasm && grpc_enabled {
		// Only compile protos for native builds with grpc feature
		CompileProtos()?;
	} else {
		if is_wasm {
			Directives.Warn(
				"Building for WASM target, skipping gRPC proto compilation",
			);
		}

		if !grpc_enabled {
			Directives.Warn(
				"grpc feature not enabled, skipping gRPC proto compilation",
			);
		}
	}

	// WASM-specific configuration
	ConfigureWASMBuild(&mut Directives, is_wasm);

	Directives.Emit().map_err(|Each| anyhow::anyhow!("{Each}"))?;

	Ok(())
}

fn CompileProtos() -> anyhow::Result<()> {
	let manifest_dir = PathBuf::from(env::var("CARGO_MANIFEST_DIR")?);

	let proto_dir = manifest_dir.join("Proto");

	let proto_file = proto_dir.join("Grove.proto");

	// `OUT_DIR`, not `Source/Protocol/Generated`. Generating into the source
	// tree put derived output where source is expected: the path had to be
	// gitignored to stay out of commits, and the file it produced was reached
	// by no `mod` at all, so every build ran tonic/prost codegen whose output
	// nothing compiles. `OUT_DIR` is per-crate build state, and a consumer
	// reaches it with `include!` - which is how `Vine` and `Air` do it.
	let out_dir = PathBuf::from(env::var("OUT_DIR")?);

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

fn ConfigureWASMBuild(Directives:&mut Build, is_wasm:bool) {
	// Set linker flags for WASM
	if is_wasm {
		// Optimize for smaller WASM binaries
		Directives.Flag("wasm32");
		Directives.Flag("web_sys_unstable_apis");
	}
}
