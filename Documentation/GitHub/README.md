# [`Grove`][Grove] 🌳 - Rust/WASM Extension Host

[`Grove`][Grove] 🌳 is the native Rust/WebAssembly extension-host Element of
CodeEditorLand. It provides the `extension-host` capability: a Wasmtime sandbox
that runs WASM-compiled VS Code extensions and presents the same VS Code API
surface as [`Cocoon`][Cocoon] 🦋. [`Grove`][Grove] 🌳 is not a store and does
not replace [`Cocoon`][Cocoon] 🦋's Node host for npm extensions.

Refer to [Architecture.md][Architecture] for the layer map and
[DeepDive.md][DeepDive] for module-level details.

---

## Table of Contents 📑

1. [Current shape](#current-shape)
2. [Source map](#source-map)
3. [Boundaries](#boundaries)
4. [Related Documentation](#related-documentation)

---

## Current shape 🧱

- **Rust/WASM host.** `Configuration/Source/Library.rs` declares the
  `LibraryGrove` library (`cdylib` + `rlib`) and `Configuration/Source/Main.rs`
  is the [`Grove`][Grove] 🌳 binary. The crate denies `unsafe_code`, warns on
  `missing_docs` and `clippy::all`, and uses the Land PascalCase module style.
- **CLI surface.** `Configuration/Source/CLI/Verb.rs` declares six verbs:
  `Standalone`, `Service`, `Host`, `Validate`, `Build` and `List`; `Host` is
  compiled only with `grpc` and `wasm` on non-wasm32 targets. `CLI::Run::Fn`
  dispatches them exhaustively. Every verb carries `--Verbose` (`-v`,
  repeatable) and `--LogFormat plain|json`.
- **Host lifecycle.** `ExtensionHost` owns the extension manager, activation
  engine, API bridge, WASM runtime and transport. Host states are `Created`,
  `Ready`, `Running`, `ShuttingDown` and `Terminated`; extension states are
  `Loaded`, `Activated`, `Deactivated` and `Error`. `ActivationEngine` runs WASM
  activation on blocking threads behind a permit pool bounded by
  `HostConfig::ActivationConcurrency`; non-WASM extensions are deferred to the
  Node host.
- **WASM runtime.** `WASM::Engine::Runtime` builds the Wasmtime engine and store
  with fuel metering, a 100 ms epoch ticker and `StoreLimits` from
  `MemoryLimits` (512 MB max / 64 MB initial by default). `ModuleLoader` loads,
  compiles, caches and instantiates modules; `HostBridge`, `FunctionExport`,
  `EventDispatcher` and `GuestMemory` own the host/guest ABI. WASI preview1
  grants are denied by default and added explicitly.
- **Transports.** `Transport::StrategyTransport` wraps `gRPC` (`grpc` feature),
  `IPC` (always compiled), `WASM` (`wasm` feature) and [`Mist`][Mist] 🌫️
  `WebSocket` (`websocket` feature). `Transport::default()` builds gRPC at
  `127.0.0.1:50050` when `grpc` is enabled, otherwise IPC.
  `Standalone --Transport` accepts `grpc`, `ipc` or `wasm`.
- **VS Code API facade.** `API::VSCode` exposes the typed facade and
  `APIBridgeImpl` registers built-in methods across `env`, `commands`,
  `extensions`, `workspace`, `window`, `languages`, `tasks`, `debug`, `scm`,
  `comments`, `notebooks`, `lm`, `authentication`, `tests`, `chat` and `l10n`.
  Supported API versions are `1.80.0` through `1.90.0`, currently `1.85.0`.
- **Telemetry.** OTLP only and opt-in for development. `DevLog` writes
  `Trace`-filtered `dev_log!` lines and debug-only spans with Unix-epoch
  nanosecond timestamps. `.env.Land.Telemetry` sets `Emit=false`,
  `Capture=false`, `Trace=` (empty) and `Record=0`; code fallback defaults are
  `Emit=true`, `Capture=true` and `Trace=all`. `Record` gates
  [`Mountain`][Mountain] ⛰️'s dev-log file sink, not an OTLP payload mirror.
- **Assembly and boundary.** `Configuration/Source/Assembly.rs` declares five
  materials (`Module`, `WASMRuntime`, `ExtensionHost`, `Transport`, `Policy`),
  requires `socket` and provides `extension-host`. `Test/Boundary.rs` pins the
  product-plane boundary.
- **Build.** Cargo only; the Element ships no shell scripts.
  `Configuration/Build.rs` compiles the gRPC proto for non-WASM targets and
  emits version metadata.

## Source map 🗺️

| Path                                                                      | Role                                                                                 |
| ------------------------------------------------------------------------- | ------------------------------------------------------------------------------------ |
| `Configuration/Source/Library.rs`                                         | Crate root; module declarations and crate attributes                                 |
| `Configuration/Source/Main.rs`                                            | Binary entry; telemetry initialization, verb parse and dispatch                      |
| `Configuration/Source/CLI/Root.rs`                                        | `clap` root parser named [`Grove`][Grove] 🌳                                         |
| `Configuration/Source/CLI/Verb.rs`                                        | Closed six-verb enum                                                                 |
| `Configuration/Source/CLI/Run/Fn.rs`                                      | Exhaustive verb dispatch                                                             |
| `Configuration/Source/CLI/Run/Modes/`                                     | `RunStandalone`, `RunService`, `RunValidation`, `RunBuild`, `RunList`, `KeepRunning` |
| `Configuration/Source/Binary/Build/RuntimeBuild.rs`                       | Host construction over a transport and live runtime                                  |
| `Configuration/Source/Binary/Build/ServiceRegister.rs`                    | `grove:*` service registration and heartbeat requests                                |
| `Configuration/Source/Binary/Main/Entry.rs`                               | Mode dispatch and validation, build and list helpers                                 |
| `Configuration/Source/Host/Extension/ExtensionHost.rs`                    | Extension host controller                                                            |
| `Configuration/Source/Host/Extension/ExtensionManager.rs`                 | Extension discovery, manifest parsing, state and statistics                          |
| `Configuration/Source/Host/Runtime/Activation/Engine/ActivationEngine.rs` | Activation engine, permit pool and live-guest dispatch                               |
| `Configuration/Source/Host/Runtime/Lifecycle/State/LifecycleManager.rs`   | Lifecycle state manager                                                              |
| `Configuration/Source/Host/Runtime/APIBridge/APIBridgeImpl.rs`            | Built-in API methods, handles, subscriptions, command and provider routing           |
| `Configuration/Source/Host/Configuration/Config.rs`                       | `HostConfig` defaults and builders                                                   |
| `Configuration/Source/Host/Configuration/Concurrency.rs`                  | `MaxConcurrentActivations` ceiling                                                   |
| `Configuration/Source/API/VSCode.rs`                                      | VS Code API facade categories                                                        |
| `Configuration/Source/API/Types/`                                         | Shared API value types                                                               |
| `Configuration/Source/API/Utils/`                                         | JSON conversion helpers                                                              |
| `Configuration/Source/API.rs`                                             | Supported API version range and check                                                |
| `Configuration/Source/WASM/Engine/Runtime.rs`                             | Wasmtime engine and store management                                                 |
| `Configuration/Source/WASM/Engine/ModuleLoader.rs`                        | Module loading, compilation, caching and instantiation                               |
| `Configuration/Source/WASM/Engine/MemoryManager.rs`                       | Allocation accounting and limits                                                     |
| `Configuration/Source/WASM/Bridge/HostBridge.rs`                          | Host function registry and codecs                                                    |
| `Configuration/Source/WASM/Bridge/FunctionExport.rs`                      | `_host` linker exports                                                               |
| `Configuration/Source/WASM/Bridge/EventDispatcher.rs`                     | Guest `on_event` and `on_request` calls                                              |
| `Configuration/Source/WASM/Bridge/GuestMemory.rs`                         | Guest allocator and memory access                                                    |
| `Configuration/Source/Transport/Strategy/Transport.rs`                    | Transport union and default selection                                                |
| `Configuration/Source/Transport/Channel/`                                 | `gRPCTransport`, `IPCTransport`, `WASMTransport`, `MistTransport`                    |
| `Configuration/Source/Transport/Factory/`                                 | Transport constructors                                                               |
| `Configuration/Source/Protocol/SpineConnection.rs`                        | Spine connection state and metrics                                                   |
| `Configuration/Source/Protocol/ProtocolConfig.rs`                         | Protocol version and Mountain endpoint defaults                                                       |
| `Configuration/Source/Common/Error.rs`                                    | Error and result types                                                               |
| `Configuration/Source/Common/Traits.rs`                                   | Shared extension and metadata traits                                                 |
| `Configuration/Source/Services/ConfigurationService.rs`                   | Extension configuration service                                                      |
| `Configuration/Source/DevLog.rs`                                          | `dev_log!`, `otel_span!`, `NowNano`, `EmitOTLPSpan`                                  |
| `Configuration/Source/Assembly.rs`                                        | Five-material Element assembly                                                       |
| `Configuration/Source/Boundary.rs`                                        | Product-plane boundary gate                                                          |
| `Configuration/Build.rs`                                                  | Build script                                                                         |
| `Proto/Grove.proto`                                                       | `GroveService` gRPC definition                                                       |
| `Source/Template.rs`                                                      | Element index card                                                                   |
| `Test/Assembly.rs`, `Test/Boundary.rs`                                    | Assembly and boundary tests                                                          |

## Boundaries 🛡️

- [`Mountain`][Mountain] ⛰️ owns policy, state, process supervision and the
  health monitor. [`Grove`][Grove] 🌳 is an extension host that
  [`Mountain`][Mountain] ⛰️ and the CLI can drive; it is not a store.
- [`Rest`][Rest] ⛱️ owns the compiled VS Code tree consumed by
  [`Cocoon`][Cocoon] 🦋 and [`Sky`][Sky] 🌌. [`Grove`][Grove] 🌳 implements its
  own VS Code API facade and does not read [`Rest`][Rest] ⛱️'s compiled tree.
- [`Cocoon`][Cocoon] 🦋 remains the Node.js host for npm-based extensions.
  [`Grove`][Grove] 🌳 is the separate Rust/WASM host; the two share the VS Code
  API surface and activation semantics so extensions can move between them.
- Wasmtime is the technical sandbox: a guest can use only the WASI directories,
  environment variables, network access and host functions granted to it.
- The [`Vine`][Vine] 🌿 gRPC contract between [`Mountain`][Mountain] ⛰️ and
  [`Cocoon`][Cocoon] 🦋 is loopback-only, token-authenticated and optionally
  TLS-wrapped. [`Grove`][Grove] 🌳's own gRPC transport uses
  `Grove.GroveService/ExtensionAPICall`.
- Telemetry is OTLP-only and dev-opt-in; `DevLog` spans are emitted in debug
  builds only.

## Related Documentation 📚

- [Architecture.md][Architecture] - layer map, transports, runtime limits and
  CLI modes
- [DeepDive.md][DeepDive] - module contracts, activation, API bridge and data
  flow
- [`Common`][Common] 🧑🏻‍🏭
- [`Mountain`][Mountain] ⛰️
- [`Cocoon`][Cocoon] 🦋
- [`Vine`][Vine] 🌿
- [Land README][LandREADME] - Land overview and Element index

---

**Project Maintainers:** Source Open
([Source/Open@Editor.Land](mailto:Source/Open@Editor.Land)) |
[GitHub Repository](https://github.com/CodeEditorLand/Grove) |
[Report an Issue](https://github.com/CodeEditorLand/Grove/issues)

---

## Reference Links 🔗

[Air]:
	https://github.com/CodeEditorLand/Air/blob/Current/Documentation/GitHub/README.md
[Cache]:
	https://github.com/CodeEditorLand/Cache/blob/Current/Documentation/GitHub/README.md
[Cocoon]:
	https://github.com/CodeEditorLand/Cocoon/blob/Current/Documentation/GitHub/README.md
[Common]:
	https://github.com/CodeEditorLand/Common/blob/Current/Documentation/GitHub/README.md
[Echo]:
	https://github.com/CodeEditorLand/Echo/blob/Current/Documentation/GitHub/README.md
[Exchange]:
	https://github.com/CodeEditorLand/Exchange/blob/Current/Documentation/GitHub/README.md
[Grove]:
	https://github.com/CodeEditorLand/Grove/blob/Current/Documentation/GitHub/README.md
[Land]: https://github.com/CodeEditorLand/Land
[Maintain]:
	https://github.com/CodeEditorLand/Maintain/blob/Current/Documentation/GitHub/README.md
[Mist]:
	https://github.com/CodeEditorLand/Mist/blob/Current/Documentation/GitHub/README.md
[Mountain]:
	https://github.com/CodeEditorLand/Mountain/blob/Current/Documentation/GitHub/README.md
[Rest]:
	https://github.com/CodeEditorLand/Rest/blob/Current/Documentation/GitHub/README.md
[SideCar]:
	https://github.com/CodeEditorLand/SideCar/blob/Current/Documentation/GitHub/README.md
[Sky]:
	https://github.com/CodeEditorLand/Sky/blob/Current/Documentation/GitHub/README.md
[Vine]:
	https://github.com/CodeEditorLand/Vine/blob/Current/Documentation/GitHub/README.md
[Wind]:
	https://github.com/CodeEditorLand/Wind/blob/Current/Documentation/GitHub/README.md
[Worker]:
	https://github.com/CodeEditorLand/Worker/blob/Current/Documentation/GitHub/README.md
[Architecture]:
	https://github.com/CodeEditorLand/Grove/blob/Current/Documentation/GitHub/Architecture.md
[DeepDive]:
	https://github.com/CodeEditorLand/Grove/blob/Current/Documentation/GitHub/DeepDive.md
[README]:
	https://github.com/CodeEditorLand/Grove/blob/Current/Documentation/GitHub/README.md
[ElementREADME]: https://github.com/CodeEditorLand/Grove/blob/Current/README.md
[LandREADME]: https://github.com/CodeEditorLand/Land/blob/Current/README.md
[Water]: https://github.com/CodeEditorLand/Water
