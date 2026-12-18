//! # Grove::Assembly: the Grove Element's Composite assembly
//!
//! ## What this is
//!
//! The `Composite::Assembly` for Grove: the materials it implements and the
//! provider keys it requires and provides.
//!
//! ## Why it exists
//!
//! Every Element is an assembly over Materials. Naming them here lets the
//! backplane fold Grove into the same graph as every other Element.
//!
//! ## What it refuses
//!
//! - A material whose Operation is outside its Division.
//! - An assembly with an unnamed material or a duplicate key.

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
