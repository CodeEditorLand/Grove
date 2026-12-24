//! # WASM::Bridge::FunctionExport::Methods::Conversion::ConvertArgsFromGuest: Convert guest arguments into the callback's JSON byte arguments
//!
//! ## Contract
//!
//! - Convert guest arguments into the callback's JSON byte arguments.
//!
//! ## Limits
//!
//! - See the item contract below for details.

use crate::WASM::Bridge::FunctionExport::Struct;

use std::sync::Arc;

use bbtree::BBTreeMap;
use anyhow::Result;
use serde::{Deserialize, Serialize};
use wasmtime::{Caller, Linker, Val};

use crate::{
	WASM::Bridge::{
		GuestMemory::{
			Constants::DefaultMemoryExport::Const as DefaultMemoryExport,
			Contract::GuestMemoryContext::Trait as GuestMemoryContext,
		},
		HostBridge::{
			Contract::{
				Callback::HostFunctionCallback::Type as HostFunctionCallback,
				Signature::{
					FunctionSignature::Struct as FunctionSignature,
					ParamType::Enum as ParamType,
					ReturnType::Enum as ReturnType,
				},
			},
			Struct as HostBridgeImpl,
			Struct as HostBridge,
		},
	},
	dev_log,
};

impl Struct {
	/// Convert guest arguments into the callback's JSON byte arguments.
	pub(in crate::WASM::Bridge::FunctionExport) fn ConvertArgsFromGuest<T:'static>(
		signature:&FunctionSignature,

		caller:&mut Caller<'_, T>,

		args:&[Val],
	) -> Result<Vec<bytes::Bytes>> {
		let mut Out = Vec::new();

		let mut Index = 0usize;

		let mut ParamIndex = 0usize;

		while ParamIndex < signature.param_types.len() {
			let Param = signature.param_types[ParamIndex];

			match Param {
				ParamType::Ptr
					if matches!(
						signature.param_types.get(ParamIndex + 1),
						Some(&ParamType::Length)
					) =>
				{
					let Pointer = match args.get(Index) {
						Some(Val::I32(value)) if *value >= 0 => *value as u32,

						_ => {
							return Err(anyhow::anyhow!(
								"parameter {} (ptr) is not a non-negative i32",
								Index
							));
						},
					};

					let Length = match args.get(Index + 1) {
						Some(Val::I32(value)) if *value >= 0 => *value as u32,

						_ => {
							return Err(anyhow::anyhow!(
								"parameter {} (length) is not a non-negative \
								 i32",
								Index + 1
							));
						},
					};

					let Bytes = caller.ReadBytes(
						DefaultMemoryExport,
						Pointer,
						Length,
					)?;

					let Text = String::from_utf8(Bytes).map_err(|error| {
						anyhow::anyhow!(
							"parameter {} is not UTF-8: {}",
							Index,
							error
						)
					})?;

					Out.push(bytes::Bytes::from(serde_json::to_vec(&Text)?));

					Index += 2;

					ParamIndex += 2;
				},

				ParamType::I32 | ParamType::Ptr | ParamType::Length => {
					let Value = match args.get(Index) {
						Some(Val::I32(value)) => *value,

						_ => {
							return Err(anyhow::anyhow!(
								"parameter {} is not i32",
								Index
							));
						},
					};

					Out.push(bytes::Bytes::from(serde_json::to_vec(&Value)?));

					Index += 1;

					ParamIndex += 1;
				},

				ParamType::I64 => {
					let Value = match args.get(Index) {
						Some(Val::I64(value)) => *value,

						_ => {
							return Err(anyhow::anyhow!(
								"parameter {} is not i64",
								Index
							));
						},
					};

					Out.push(bytes::Bytes::from(serde_json::to_vec(&Value)?));

					Index += 1;

					ParamIndex += 1;
				},

				ParamType::F32 => {
					let Value = match args.get(Index) {
						Some(Val::F32(bits)) => f32::from_bits(*bits),

						_ => {
							return Err(anyhow::anyhow!(
								"parameter {} is not f32",
								Index
							));
						},
					};

					Out.push(bytes::Bytes::from(serde_json::to_vec(&Value)?));

					Index += 1;

					ParamIndex += 1;
				},

				ParamType::F64 => {
					let Value = match args.get(Index) {
						Some(Val::F64(bits)) => f64::from_bits(*bits),

						_ => {
							return Err(anyhow::anyhow!(
								"parameter {} is not f64",
								Index
							));
						},
					};

					Out.push(bytes::Bytes::from(serde_json::to_vec(&Value)?));

					Index += 1;

					ParamIndex += 1;
				},
			}
		}

		Ok(Out)
	}
}
