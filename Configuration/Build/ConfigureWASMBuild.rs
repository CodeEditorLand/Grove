//! # Build::ConfigureWASMBuild: add the WASM build cfg flags

use Compositional::Build::Build::Struct as Build;

/// Add `wasm32` and `web_sys_unstable_apis` cfg flags when the target is WASM.
pub(super) fn Fn(Directives:&mut Build, is_wasm:bool) {
	// Set linker flags for WASM
	if is_wasm {
		// Optimize for smaller WASM binaries
		Directives.Flag("wasm32");
		Directives.Flag("web_sys_unstable_apis");
	}
}
