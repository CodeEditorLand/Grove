//! # Host::Runtime::APIBridge::APIBridgeImpl::Methods::Registration::BuiltinMethods: the typed built-in API method rows
//!
//! ## Contract
//!
//! - `Shape::Enum` is the closed built-in method family: `Bridge`
//!   (`api.dispose`), `Event` (`*.onDid*`/`*.onWill*` subscriptions), `Handle`
//!   (per-object handle methods) and `Api` (namespace methods and properties).
//! - `Row` is one typed built-in method row (`Name`, `Description`, `Shape`,
//!   `Origin`); `Const: Table` is the one built-in method surface and `Rows()`
//!   returns its rows. The rows are the generated `BuiltinMethods` projection
//!   `include!`d from
//!   `Element/Grove/Configuration/Generated/BuiltinMethods.rs`, produced by
//!   Maintain's `Maintain.GroveAPIBridge` derivation from
//!   `Store::Upstream::VSCodeDTSSurface` facts and the typed Grove APIBridge
//!   policy rows; `Origin` records `Upstream.VSCodeDTSSurface/<Index:05>` for
//!   an upstream-derived row or `Grove.APIBridge.Policy/<Name>` for a declared
//!   policy row.
//! - `Validate(Table)` refuses an empty name, an empty description, an unknown
//!   origin and a repeated name; `RegisterBuiltinMethods` registers one
//!   `APIMethodInfo` per row and the APIBridge test proves every row names a
//!   `DispatchBuiltin` arm and every arm names a row.
//! - `Contains(Name)` is the typed known-method lookup over the generated
//!   rows; `DispatchBuiltin` guards through it before its behavior arms, so a
//!   method outside the generated surface takes the same not-dispatched error
//!   path without a second hand list.
//!
//! ## Limits
//!
//! - Names, descriptions, families and origins are generated from the upstream
//!   surface facts and the typed Grove policy; `Shape`, `Row`, `Table`,
//!   `Validate` and the dispatch registration stay authored here.

// Closed built-in API method family.
Common::Notice::Define_Closed_Module!(
	Shape,
	Default = Api,
	Bridge,
	Api,
	Event,
	Handle
);

/// One typed built-in API method row.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub struct Row {
	/// Built-in method name as dispatched by `DispatchBuiltin`.
	pub Name: &'static str,

	/// One-line method description surfaced by `GetMethods`.
	pub Description: &'static str,

	/// Built-in method family.
	pub Shape: Shape::Enum,

	/// Provenance identity of this row.
	pub Origin: &'static str,
}

/// One typed built-in method table.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub struct Table {
	/// Ordered built-in method rows.
	pub Rows: &'static [Row],
}

include!("../../../../../../../Generated/BuiltinMethods.rs");

/// The one built-in method row owner.
pub const Const: Table = Table { Rows: Const_Rows };

/// Every built-in method row, in registration order.
pub fn Rows() -> &'static [Row] { Const.Rows }

/// Whether one method name is a generated built-in method row.
pub fn Contains(Name: &str) -> bool { Rows().iter().any(|Row| Row.Name == Name) }

/// Validate that every row has a name, description, known origin and unique
/// name.
pub fn Validate(Table: &Table) -> Result<(), String> {
	for (Index, Row) in Table.Rows.iter().enumerate() {
		if Row.Name.trim().is_empty() {
			return Err(format!("built-in method row {Index} has no name"));
		}

		if Row.Description.trim().is_empty() {
			return Err(format!(
				"built-in method `{}` has no description",
				Row.Name
			));
		}

		if !Row.Origin.starts_with("Upstream.VSCodeDTSSurface/")
			&& !Row.Origin.starts_with("Grove.APIBridge.Policy/")
		{
			return Err(format!(
				"built-in method `{}` has unknown origin `{}`",
				Row.Name, Row.Origin
			));
		}

		if Table.Rows[..Index].iter().any(|Other| Other.Name == Row.Name) {
			return Err(format!(
				"built-in method `{}` is registered twice",
				Row.Name
			));
		}
	}

	Ok(())
}
