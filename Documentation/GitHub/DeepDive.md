<table>
	<tr>
		<td colspan="1">
			<h3 align="center">
				<picture>
					<source media="(prefers-color-scheme: dark)" srcset="https://editor.land/Dark/Image/GitHub/Land.svg" />
					<source media="(prefers-color-scheme: light)" srcset="https://editor.land/Image/GitHub/Land.svg" />
					<img width="28" alt="Land Logo" src="https://editor.land/Image/GitHub/Land.svg" />
				</picture>
			</h3>
		</td>
		<td colspan="3" valign="top">
			<h3 align="center">
				Grove&#x2001;🌳
			</h3>
		</td>
	</tr>
</table>

---

# [**Grove**][Grove] 🌳 Deep Dive

[`Grove`][Grove] 🌳 is the native `Rust`/`WebAssembly` extension host for
[`Land`][Land] 🏞️. It runs `WASM`-compiled `VS Code` extensions in a `Wasmtime`
sandbox, presents the same `VS Code` API surface as [`Cocoon`][Cocoon] 🦋, and
reaches [`Mountain`][Mountain] ⛰️ over `gRPC`, `IPC`, direct `WASM` calls or the
[`Mist`][Mist] 🌫️ `WebSocket` transport. It is not a store and does not replace
[`Cocoon`][Cocoon] 🦋's `Node.js` host for npm extensions.

---

## Table of Contents 📑

1. [Architecture](#architecture)
2. [Key Modules](#key-modules)
3. [Activation and API Bridge](#activation-and-api-bridge)
4. [Data Flow](#data-flow)
5. [Integration Points](#integration-points)
6. [Configuration](#configuration)
7. [Build and Features](#build-and-features)
8. [Telemetry and Logging](#telemetry-and-logging)
9. [Related Documentation](#related-documentation)

---

## Architecture 🏗️

[`Grove`][Grove] 🌳 is organized into a command surface and five runtime layers:
the `Host` layer manages extension lifecycle, the `API` layer presents the
`VS Code` facade, the `WASM` layer runs guest modules, the `Transport` layer
reaches [`Mountain`][Mountain] ⛰️, and the `Protocol` layer models the `Spine`
connection. [`Common`][Common] 🧑🏻‍🏭, `Services`, `DevLog`, `Metadata`, `Boundary`
and `Assembly` support them.

```mermaid
graph TB
    subgraph "Grove - Rust/WASM Extension Host"
        CLI["CLI/ Root · Verb · Run"]
        Binary["Binary/ RuntimeBuild · ServiceRegister · Entry"]
        Host["Host/ ExtensionHost · ExtensionManager"]
        Runtime["Host/Runtime/ Activation · Lifecycle · APIBridge"]
        WASM["WASM/Engine/ Runtime · ModuleLoader · MemoryManager"]
        Bridge["WASM/Bridge/ HostBridge · FunctionExport · EventDispatcher · GuestMemory"]
        API["API/ VSCode · Types · Utils"]
        Transport["Transport/ Strategy · Channel · Factory"]
        Protocol["Protocol/ SpineConnection · ProtocolConfig"]
    end

    subgraph "Mountain - Rust Backend"
        Service["GroveService / gRPC / IPC / Mist"]
    end

    CLI --> Binary
    Binary --> Host
    Host --> Runtime
    Host --> WASM
    WASM --> Bridge
    Runtime --> API
    Runtime --> Transport
    Bridge --> WASM
    Transport --> Protocol
    Transport --> Service
```

---

## Key Modules 🗺️

| Path                                                                      | Description                                                                                                              |
| ------------------------------------------------------------------------- | ------------------------------------------------------------------------------------------------------------------------ |
| `Configuration/Source/Library.rs`                                         | Crate root; declares the modules and denies `unsafe_code`                                                                |
| `Configuration/Source/Main.rs`                                            | Binary entry; initializes shared telemetry, parses the verb and dispatches                                               |
| `Configuration/Source/CLI/Root.rs`                                        | `clap` root parser named [`Grove`][Grove] 🌳 with one optional verb                                                      |
| `Configuration/Source/CLI/Verb.rs`                                        | Closed verb enum: `Standalone`, `Service`, `Host`, `Validate`, `Build`, `List`                                           |
| `Configuration/Source/CLI/Run/Fn.rs`                                      | Exhaustive verb dispatch                                                                                                 |
| `Configuration/Source/CLI/Run/Modes/RunStandalone.rs`                     | Builds the standalone host, transport and WASI grants                                                                    |
| `Configuration/Source/CLI/Run/Modes/RunService.rs`                        | Registers with [`Mountain`][Mountain] ⛰️ and keeps running                                                               |
| `Configuration/Source/CLI/Run/Modes/RunValidation.rs`                     | Validates one extension manifest                                                                                         |
| `Configuration/Source/CLI/Run/Modes/RunBuild.rs`                          | Validates and copies a pre-built `WASM` module                                                                           |
| `Configuration/Source/CLI/Run/Modes/RunList.rs`                           | Lists discovered extensions                                                                                              |
| `Configuration/Source/Binary/Build/RuntimeBuild.rs`                       | `BuildHost`, `BuildHostWithDefaults`, `BuildMinimalHost` and `ValidateConfig`                                            |
| `Configuration/Source/Binary/Build/ServiceRegister.rs`                    | `grove:registerService`, heartbeat, unregister and query requests                                                        |
| `Configuration/Source/Binary/Main/Entry.rs`                               | Mode dispatch and validation, build and list helpers                                                                     |
| `Configuration/Source/Binary/Main/CLIArgs.rs`                             | Standalone argument record and defaults                                                                                  |
| `Configuration/Source/Host/Extension/ExtensionHost.rs`                    | Main controller: manager, activation engine, API bridge, runtime and transport                                           |
| `Configuration/Source/Host/Extension/ExtensionManager.rs`                 | Discovery, manifest parsing, extension state and statistics                                                              |
| `Configuration/Source/Host/Runtime/Activation/Engine/ActivationEngine.rs` | Activation engine, permit pool, history and live-guest dispatch                                                          |
| `Configuration/Source/Host/Runtime/Lifecycle/State/LifecycleManager.rs`   | Lifecycle state manager                                                                                                  |
| `Configuration/Source/Host/Runtime/APIBridge/APIBridgeImpl.rs`            | Built-in API methods, handles, subscriptions, command and provider routing                                               |
| `Configuration/Source/Host/Configuration/Config.rs`                       | `HostConfig`: capacity, lazy activation, hot reload, discovery paths and API logging                                     |
| `Configuration/Source/Host/Configuration/Concurrency.rs`                  | `MaxConcurrentActivations` ceiling                                                                                       |
| `Configuration/Source/API/VSCode.rs`                                      | `VS Code` API facade categories (`CommandSurface`, `ExtensionSurface`, and others)                                       |
| `Configuration/Source/API/Types/`                                         | Shared API value types                                                                                                   |
| `Configuration/Source/API/Utils/`                                         | JSON value conversion helpers                                                                                            |
| `Configuration/Source/API.rs`                                             | Supported API range (`1.80.0`-`1.90.0`) and `IsAPIVersionSupported`                                                      |
| `Configuration/Source/WASM/Engine/Runtime.rs`                             | `Wasmtime` engine and store management, epoch ticker and fuel metering                                                   |
| `Configuration/Source/WASM/Engine/ModuleLoader.rs`                        | Module loading, compilation, caching and instantiation                                                                   |
| `Configuration/Source/WASM/Engine/MemoryManager.rs`                       | Allocation accounting and configured memory limits                                                                       |
| `Configuration/Source/WASM/Bridge/HostBridge.rs`                          | Host function registry, async callbacks and value codecs                                                                 |
| `Configuration/Source/WASM/Bridge/FunctionExport.rs`                      | Exports host functions to a `Wasmtime` linker under `_host`                                                              |
| `Configuration/Source/WASM/Bridge/EventDispatcher.rs`                     | Calls guest `on_event` and `on_request` exports                                                                          |
| `Configuration/Source/WASM/Bridge/GuestMemory.rs`                         | Guest allocator, memory reads and writes                                                                                 |
| `Configuration/Source/WASM/Engine/Runtime/Contract/WASMConfig.rs`         | Runtime configuration and WASI capability grants                                                                         |
| `Configuration/Source/WASM/Limit/`                                        | Default memory limit, execution time and table size                                                                      |
| `Configuration/Source/Transport/Strategy/Transport.rs`                    | Transport union: `gRPC`, `IPC`, `WASM`, `WebSocket`                                                                      |
| `Configuration/Source/Transport/Strategy/TransportStrategy.rs`            | Transport strategy trait                                                                                                 |
| `Configuration/Source/Transport/Channel/gRPCTransport.rs`                 | `Grove.GroveService/ExtensionAPICall` over `tonic`                                                                       |
| `Configuration/Source/Transport/Channel/IPCTransport.rs`                  | Unix socket or Windows named pipe transport                                                                              |
| `Configuration/Source/Transport/Channel/WASMTransport.rs`                 | Direct module calls through the `WASM` runtime                                                                           |
| `Configuration/Source/Transport/Channel/MistTransport.rs`                 | JSON-RPC over [`Mist`][Mist] 🌫️ `WebSocket` (`websocket` feature)                                                        |
| `Configuration/Source/Transport/Factory/`                                 | `CreategRPCTransport`, `CreateIPCTransport`, `CreateWASMTransport`, `CreateWebSocketTransport`, `CreateDefaultTransport` |
| `Configuration/Source/Protocol/SpineConnection.rs`                        | `Spine` connection state, heartbeat config and metrics                                                                   |
| `Configuration/Source/Protocol/ProtocolConfig.rs`                         | Protocol endpoint, timeout, heartbeat, buffer, TLS and compression fields                                                |
| `Configuration/Source/Protocol/MessageType.rs`                            | Protocol message type enum                                                                                               |
| `Configuration/Source/Protocol/Constants.rs`                              | Protocol defaults                                                                                                        |
| `Configuration/Source/Common/Error.rs`                                    | `GroveError` and `GroveResult`                                                                                           |
| `Configuration/Source/Common/Traits.rs`                                   | Shared extension, metadata, configuration and lifecycle traits                                                           |
| `Configuration/Source/Services/ConfigurationService.rs`                   | Extension-level configuration service                                                                                    |
| `Configuration/Source/Services/Service.rs`                                | `Service` trait (`name`, `start`, `stop`, `IsRunning`)                                                                   |
| `Configuration/Source/DevLog.rs`                                          | `dev_log!`, `otel_span!`, `NowNano` and `EmitOTLPSpan`                                                                   |
| `Configuration/Source/Assembly.rs`                                        | `Composite::Element_Assembly!` declaration                                                                               |
| `Configuration/Source/Boundary.rs`                                        | Product-plane boundary gate                                                                                              |
| `Configuration/Source/Metadata.rs`                                        | Version and build metadata                                                                                               |
| `Configuration/Build.rs`                                                  | `vergen` metadata, proto compilation and `WASM` build flags                                                              |
| `Proto/Grove.proto`                                                       | `GroveService` gRPC definition                                                                                           |
| `Source/Template.rs`                                                      | Element index card (`🌳`)                                                                                                |
| `Test/Assembly.rs`, `Test/Boundary.rs`                                    | Element assembly and boundary tests                                                                                      |

---

## Activation and API Bridge ⚡

### Activation 🚀

- `ExtensionManager::LoadExtension` reads `package.json` or `manifest.json`,
  derives the extension id from `publisher.name`, and classifies the extension:
  `WASM` when `extension.wasm` is present, `Native` when `Cargo.toml` is
  present, `JavaScript` when `main` names an existing `.js` or `.ts` file,
  otherwise `Unknown`
- `ActivationEvent::FromStr` parses `*`, `onStartup`, `onCommand:`,
  `onLanguage:`, `workspaceContains:`, `onView:`, `onUri:` and `onFiles:`; any
  other string becomes `Custom`
- `WildMatch` is case-insensitive and interprets one leading or one trailing
  `*`; an interior `*` is literal
- `ActivationEngine::activate` acquires a permit from a semaphore bounded by
  `HostConfig::ActivationConcurrency` (clamped to
  `1..=MaxConcurrentActivations`) and runs the guest lifecycle on a blocking
  thread
- For a `WASM` extension, `ModuleLoader::LoadFromFile` compiles the module,
  `InstantiateCompiled` creates the store, linker and instance, the optional
  `activate` export is called as `() -> ()`, and the live guest is registered
  with `EventDispatcher`
- A module without an `activate` export is still instantiated and registered;
  activation reports success and the guest receives events through `on_event`
- `JavaScript`, `Native` and `Unknown` extensions are deferred to the host
  ([`Cocoon`][Cocoon] 🦋/`Node`); [`Grove`][Grove] 🌳 does not activate them
  itself
- `ActivationEngine::deactivate` removes the activation handler, unregisters the
  guest (dropping its store and memory), sets extension state to `Deactivated`,
  and `ExtensionHost::deactivate` purges the bridge's subscriptions, provider
  registrations, commands and retained handles

### API Bridge 🌉

`APIBridgeImpl` registers the built-in method surface and dispatches each call
through `DispatchBuiltin`:

- Namespaces: `env.*`, `commands.*`, `extensions.*`, `workspace.*`, `window.*`,
  `languages.*`, `tasks.*`, `debug.*`, `scm.*`, `comments.*`, `notebooks.*`,
  `lm.*`, `authentication.*`, `tests.*`, `chat.*` and `l10n.*`
- `workspace.fs.*` (`readFile`, `writeFile`, `stat`, `readDirectory`,
  `createDirectory`, `delete`, `rename`, `copy`), `workspace.encode`/`decode`,
  `env.clipboard.readText`/`writeText`, `env.openExternal`, `env.asExternalUri`,
  `window.createTreeView`, `window.registerCustomEditorProvider`, `api.dispose`
  and `window.progress.report`/`end` are built-ins
- Per-object built-ins operate on a handle returned by the matching
  create/register call: `window.outputChannel.*`, `window.terminal.*`,
  `window.webviewPanel.*`, `window.treeView.*`, `window.quickPick.*`,
  `window.inputBox.*`, `window.statusBarItem.*` and
  `languages.diagnosticCollection.*`
- Event built-ins record the calling extension in `event_subscriptions` and
  return a handle that retains its `Disposable`; disposing the handle removes
  the subscription
- Provider-registration built-ins record `(method, id) -> extension_id` in
  `provider_registrations`; `DispatchMountainProviderRequest` maps
  [`Mountain`][Mountain] ⛰️'s `$provide*`/`$prepare*`/`$resolve*`/`$release*`
  requests to `InvokeProviderCallback`
- `commands.registerCommand`/`registerTextEditorCommand` record
  `command id -> extension_id`; `commands.executeCommand` routes a registered
  command to its extension's guest through
  `InvokeProviderCallback(method, id, "execute", args)` before falling back to
  [`Mountain`][Mountain] ⛰️
- `CreateContext`, `UpdateContext`, `RemoveContext`, `RemoveExtension` and
  `Stats` manage per-extension bridge contexts
- Custom handlers registered with `RegisterMethod` are synchronous; replacing a
  built-in removes its built-in dispatch
- `workspace.getConfiguration` returns the cached section snapshot; event
  delivery is host-driven; without a wired dispatcher `EmitEvent` returns an
  empty result list
- The inbound transport must call `DispatchMountainProviderRequest` for a
  [`Mountain`][Mountain] ⛰️ reverse request to reach a guest; the `gRPC`
  transport carries guest-to-[`Mountain`][Mountain] ⛰️ calls only

---

## Data Flow 🔄

```mermaid
sequenceDiagram
    participant Mountain as Mountain
    participant Grove as Grove Host
    participant Activation as ActivationEngine
    participant WASM as WASM Runtime
    participant Extension as WASM Extension

    Mountain->>Grove: GroveService request / CLI verb
    Grove->>Grove: ExtensionManager.LoadExtension(path)
    Grove->>Activation: activate(extension_id)
    Activation->>WASM: ModuleLoader.LoadFromFile(entry)
    WASM-->>Activation: CompiledModule
    Activation->>WASM: InstantiateCompiled(compiled)
    WASM-->>Activation: WASMInstance
    Activation->>Extension: activate() (optional)
    Activation->>Grove: EventDispatcher.RegisterGuest
    Extension->>Grove: APICallRequest
    Grove->>Grove: APIBridgeImpl built-in dispatch
    Grove->>Mountain: Transport send (gRPC / IPC / Mist)
    Mountain-->>Grove: reply bytes
    Grove-->>Extension: APICallResponse
    Grove->>Extension: on_event / on_request
```

---

## Integration Points 🔌

| Connecting Element          | Direction     | Mechanism                                                                                                          | Description                                                                                                                                    |
| --------------------------- | ------------- | ------------------------------------------------------------------------------------------------------------------ | ---------------------------------------------------------------------------------------------------------------------------------------------- |
| [**Mountain**][Mountain] ⛰️ | Bidirectional | `gRPC` `Grove.GroveService/ExtensionAPICall`, `IPC`, [`Mist`][Mist] 🌫️ `WebSocket`, `grove:*` service registration | [`Mountain`][Mountain] drives API calls and service registration; [`Grove`][Grove] 🌳 forwards API calls back to [`Mountain`][Mountain]        |
| [**Cocoon**][Cocoon] 🦋     | Sibling       | Shared `VS Code` API surface                                                                                       | [`Grove`][Grove] 🌳 implements the same API surface as [`Cocoon`][Cocoon] for extension portability                                            |
| [**Common**][Common] 🧑🏻‍🏭     | Dependency    | Shared telemetry, DTO and error contracts                                                                          | [`Grove`][Grove] 🌳 initializes `Common::Telemetry` at boot and uses shared DTO and error conventions                                          |
| [**Mist**][Mist] 🌫️         | Optional      | `WebSocket` JSON-RPC (`websocket` feature)                                                                         | `MistTransport` uses `MountainWebSocketSecret` for shared-secret authentication                                                                |
| [**Rest**][Rest] ⛱️         | Boundary      | Compiled `VS Code` tree                                                                                            | [`Rest`][Rest] owns the compiled tree consumed by [`Cocoon`][Cocoon] 🦋 and [`Sky`][Sky] 🌌; [`Grove`][Grove] 🌳 implements its own API facade |
| [**Vine**][Vine] 🌿         | Boundary      | gRPC contract between [`Mountain`][Mountain] ⛰️ and [`Cocoon`][Cocoon] 🦋                                          | Loopback-only, token-authenticated, optionally TLS-wrapped                                                                                     |
| **WASM extensions**         | Runtime       | `Wasmtime` sandbox                                                                                                 | Extensions run through `ModuleLoader`, `MemoryManager`, `HostBridge` and `EventDispatcher`                                                     |

---

## Configuration ⚙️

| Option                            | CLI flag / API                                               | Default                                                                                                              | Description                                                                                                                                                                             |
| --------------------------------- | ------------------------------------------------------------ | -------------------------------------------------------------------------------------------------------------------- | --------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------- |
| Verb                              | First positional argument                                    | Required                                                                                                             | `Standalone`, `Service`, `Host`, `Validate`, `Build` or `List` (`Host` is compiled only with `grpc` and `wasm` on non-wasm32 targets)                                                   |
| Extension path                    | `--Extension`                                                | Unset                                                                                                                | Extension directory or manifest for `Standalone`                                                                                                                                        |
| Transport                         | `--Transport`                                                | `grpc`, `ipc`, `wasm` accepted                                                                                       | Standalone transport; any other value is refused                                                                                                                                        |
| gRPC address                      | `--gRPCAddress`                                              | `127.0.0.1:50051`                                                                                                    | Standalone gRPC address                                                                                                                                                                 |
| [`Mountain`][Mountain] ⛰️ address | `--MountainAddress`                                          | `127.0.0.1:50050`                                                                                                    | `Service` registration address; default gRPC endpoint                                                                                                                                   |
| Service name                      | `--ServiceName`                                              | `grove-host`                                                                                                         | Service registration name                                                                                                                                                               |
| Auto reconnect                    | `--AutoReconnect`                                            | Off                                                                                                                  | Accepted; the current registration path does not re-establish a dropped connection                                                                                                      |
| WASI                              | `--Wasi`                                                     | Off for the CLI flag; `WASMConfig::default()` has WASI on                                                            | Enables WASI preview1 in the `Standalone` runtime configuration                                                                                                                         |
| Memory limit                      | `--MemoryLimitMb` / `WASMConfig::memory_limit_mb`            | `512` MB                                                                                                             | Default from `WASM::Limit::DefaultMemoryLimitMB`                                                                                                                                        |
| Execution time                    | `--MaxExecutionTimeMs` / `WASMConfig::max_execution_time_ms` | `30000` ms                                                                                                           | Default from `WASM::Limit::DefaultMaxExecutionTimeMilliseconds`                                                                                                                         |
| WASI directories                  | `--PreopenedDir`, `--PreopenedDirRw`                         | None                                                                                                                 | Read-only and read-write preopens (`HOST` or `HOST=GUEST`)                                                                                                                              |
| WASI environment                  | `--WasiEnv`                                                  | None                                                                                                                 | One `KEY=VALUE` grant; repeatable                                                                                                                                                       |
| WASI network                      | `--AllowNetwork`                                             | Off                                                                                                                  | Allows TCP, UDP and name lookup                                                                                                                                                         |
| Compilation cache                 | `--CacheDir`, `--EnableCache`                                | Off                                                                                                                  | Wasmtime engine cache; `--CacheDir` enables the cache                                                                                                                                   |
| Host config                       | `HostConfig::default`                                        | Lazy activation on; hot reload off; API logging off                                                                  | Discovery paths default to the user's VS Code extension directory and the [`Grove`][Grove] 🌳 extension directory under the home directory; max extensions = `MaxConcurrentActivations` |
| Protocol                          | `ProtocolConfig::default`                                    | Version `1.0.0`, endpoint `127.0.0.1:50050`, 5000 ms timeout, 30 s heartbeat, 8192 B buffer, TLS and compression off | `Spine` connection configuration                                                                                                                                                        |
| API version                       | `API::VSCodeAPIVersion`                                      | `1.85.0` (range `1.80.0`-`1.90.0`)                                                                                   | Supported `VS Code` API version                                                                                                                                                         |
| Service flags                     | `--MountainAddress`, `--ServiceName`, `--AutoReconnect`      | `127.0.0.1:50050`, `grove-host`, off                                                                                 | `Service` mode                                                                                                                                                                          |
| Validate flags                    | `--ManifestPath`, `--Detailed`                               | Required path, off                                                                                                   | `Validate` mode                                                                                                                                                                         |
| Build flags                       | `--Source`, `--Output`, `--OptLevel`, `--Target`             | `--OptLevel` `3`                                                                                                     | `Build` validates and copies a pre-built `.wasm`; opt level and target are accepted but unused                                                                                          |
| List flags                        | `--Detailed`                                                 | Off                                                                                                                  | Discovery output only; entries are reported inactive                                                                                                                                    |
| Logging                           | `--Verbose`, `--LogFormat`                                   | `0` (WARN), `plain`                                                                                                  | Repeatable `-v`; plain or JSON output                                                                                                                                                   |

---

## Build and Features 📦

| Feature     | Default | Description                                                                   |
| ----------- | ------- | ----------------------------------------------------------------------------- |
| `grpc`      | Yes     | gRPC transport (`tonic`, `prost`, `tonic-prost`) and `GroveService` bindings  |
| `wasm`      | Yes     | `Wasmtime` runtime (`wasmtime`, `wasmtime-wasi`, `reqwest`) and `WASM` module |
| `websocket` | No      | [`Mist`][Mist] 🌫️ `WebSocket` JSON-RPC transport                              |

```bash
# gRPC + WASM (default)
cargo build --release

# gRPC only
cargo build --release --no-default-features --features grpc

# WASM only
cargo build --release --no-default-features --features wasm

# Add the Mist WebSocket transport
cargo build --release --features websocket
```

- `Configuration/Build.rs` emits `vergen` metadata, compiles `Proto/Grove.proto`
  for non-WASM targets when `grpc` is enabled, and sets the `WASM` build flags
- `Configuration/Source/Binary/Build/RuntimeBuild.rs` validates that
  `HostConfig::max_extensions` is non-zero and builds the host over a live
  runtime
- `Test/Assembly.rs` proves the five-material assembly; `Test/Boundary.rs` pins
  the product-plane boundary

---

## Telemetry and Logging 📡

Telemetry is OTLP-only and opt-in for development.

- `Main.rs` calls `Common::Telemetry::Initialize::Fn` with tier
  [`Grove`][Grove] 🌳 at boot
- `DevLog.rs` `dev_log!` writes only when `Trace` enables the tag; `Trace=all`
  and `Trace=short` enable every tag
- `NowNano` returns the shared timestamp in nanoseconds since the Unix epoch
- `EmitOTLPSpan` emits a span through
  `Console::Telemetry::Emit::Traces::Span_Gated::Fn` with tier `"grove"` in
  debug builds only; `otel_span!` ends the span at `NowNano`
- `.env.Land.Telemetry` sets `Emit=false`, `Capture=false`, `Trace=` (empty) and
  `Record=0`; code fallback defaults are `Emit=true`, `Capture=true` and
  `Trace=all`; `Record` gates [`Mountain`][Mountain] ⛰️'s dev-log file sink, not
  an OTLP payload mirror
- `--Verbose`/`-v` and `--LogFormat` install a `tracing` subscriber with plain
  or JSON output

---

## Related Documentation 📚

- [Architecture][Architecture] - layer map, transports and runtime limits
- [README][README] - Element index, current shape and source map
- [Common][CommonArchitecture] 🧑🏻‍🏭
- [Mountain][MountainArchitecture] ⛰️
- [Cocoon][CocoonArchitecture] 🦋
- [Vine][VineArchitecture] 🌿
- [InterComponentProtocol][InterComponentProtocol]
- [RustInfrastructure][RustInfrastructure]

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
[Editor]: https://github.com/DependencyCodeEditorLand/Editor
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
[Water]: https://github.com/CodeEditorLand/Water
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
[CommonArchitecture]:
	https://github.com/CodeEditorLand/Common/blob/Current/Documentation/GitHub/Architecture.md
[MountainArchitecture]:
	https://github.com/CodeEditorLand/Mountain/blob/Current/Documentation/GitHub/Architecture.md
[CocoonArchitecture]:
	https://github.com/CodeEditorLand/Cocoon/blob/Current/Documentation/GitHub/Architecture.md
[VineArchitecture]:
	https://github.com/CodeEditorLand/Vine/blob/Current/Documentation/GitHub/Architecture.md
[InterComponentProtocol]:
	https://github.com/CodeEditorLand/Land/blob/Current/Documentation/GitHub/InterComponentProtocol.md
[RustInfrastructure]:
	https://github.com/CodeEditorLand/Land/blob/Current/Documentation/GitHub/RustInfrastructure.md
