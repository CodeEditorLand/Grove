//! # Assembly: the Grove Element's Composite assembly
//!
//! ## Contract
//!
//! - `Connective::Element_Assembly!`: declares Grove's five materials
//!   (`Module`, `WASMRuntime`, `ExtensionHost`, `Transport`, `Policy`), the
//!   `socket` provider it requires and the `extension-host` key it provides.
//!
//! ## Limits
//!
//! - Declares the assembly only; the macro expansion owns material validation
//!   and graph folding.

Connective::Element_Assembly! {
	Name: "Grove",

	Materials: [
		("Module", Notation, "Encode", "wasm", "module"),

		("WASMRuntime", Motion, "Invoke", "module", "result"),

		("ExtensionHost", Exchange, "Stream", "event", "message"),

		("Transport", Exchange, "Route", "peer", "frame"),

		("Policy", Formation, "Constrain", "rule", "decision")
	],

	Requires: ["socket"],

	Provides: ["extension-host"],
}
