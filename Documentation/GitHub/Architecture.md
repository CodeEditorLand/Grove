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

# [**Grove**][Grove] 🌳 Architecture

[`Grove`][Grove] 🌳 is the native `Rust`/`WebAssembly` extension host for
[`Land`][Land] 🏞️. It provides the `extension-host` capability: a `Wasmtime`
sandbox that runs `WASM`-compiled `VS Code` extensions and shares the `VS Code`
API surface with [`Cocoon`][Cocoon] 🦋. [`Grove`][Grove] 🌳 is not a store and
does not replace [`Cocoon`][Cocoon] 🦋's `Node.js` host for npm extensions.

---

## Table of Contents 📑

1. [Overview](#overview)
2. [Architecture](#architecture)
3. [Transports](#transports)
4. [WASM Runtime](#wasm-runtime)
5. [VS Code API Surface](#vs-code-api-surface)
6. [Extension Lifecycle](#extension-lifecycle)
7. [CLI and Modes](#cli-and-modes)
8. [Feature Gates](#feature-gates)
9. [Telemetry and Logging](#telemetry-and-logging)
10. [Related Documentation](#related-documentation)

---

```mermaid
graph TB
    subgraph Grove["Grove Rust/WASM Extension Host"]
        CLI["CLI::Root / CLI::Run<br/>Standalone · Service · Validate · Build · List"]
        BINARY["Binary<br/>RuntimeBuild / ServiceRegister / Entry"]
        HOST["Host<br/>ExtensionHost / ExtensionManager<br/>Activation / Lifecycle / APIBridge"]
        API["API<br/>VSCode / Types / Utils"]
        WASM["WASM<br/>Engine: Runtime / ModuleLoader / MemoryManager<br/>Bridge: HostBridge / FunctionExport / EventDispatcher / GuestMemory"]
        TRANSPORT["Transport<br/>Strategy + Channel<br/>gRPC / IPC / WASM / Mist WebSocket"]
        PROTOCOL["Protocol<br/>SpineConnection / ProtocolConfig / MessageType"]

        CLI --> BINARY
        BINARY --> HOST
        HOST --> API
        HOST --> WASM
        HOST --> TRANSPORT
        API --> TRANSPORT
        TRANSPORT --> PROTOCOL
    end

    TRANSPORT <-->|"gRPC GroveService / IPC / WebSocket"| MOUNTAIN["Mountain"]
```

## Overview 📋

[`Grove`][Grove] 🌳 is a `Rust` binary and library with these characteristics:

- Runs `WASM`-compiled `VS Code` extensions in a `Wasmtime` sandbox with
  explicit host functions and configurable memory and execution limits
- Implements a `VS Code` API facade for versions `1.80.0` through `1.90.0`
  (current `1.85.0`) and shares that surface with [`Cocoon`][Cocoon] 🦋
- Communicates with [`Mountain`][Mountain] ⛰️ over `gRPC`, `IPC`, direct `WASM`
  calls or the [`Mist`][Mist] 🌫️ `WebSocket` transport
- Declares five Element materials (`Module`, `WASMRuntime`, `ExtensionHost`,
  `Transport`, `Policy`), requires a `socket` and provides `extension-host`

| Attribute     | Value                                                                                                                                     |
| ------------- | ----------------------------------------------------------------------------------------------------------------------------------------- |
| Language      | `Rust` (edition 2024)                                                                                                                     |
| Crate type    | `cdylib` + `rlib` library (`LibraryGrove`) and [`Grove`][Grove] 🌳 binary                                                                 |
| WASM runtime  | `Wasmtime` with `wasmtime-wasi` preview1                                                                                                  |
| Transports    | `gRPC`, `IPC`, `WASM`, [`Mist`][Mist] 🌫️ `WebSocket` (`websocket` feature)                                                                |
| Default flags | `grpc`, `wasm`                                                                                                                            |
| Assembly      | Requires `socket`; provides `extension-host`                                                                                              |
| Shell scripts | None                                                                                                                                      |
| Dependencies  | [`Common`][Common] 🧑🏻‍🏭, `Composite`, `Compositional`, `Console`, `Hosted`, `Lexeme`, optional [`Mist`][Mist] 🌫️; `wasmtime`, `tonic`, etc. |

---

## Architecture 🏗️

[`Grove`][Grove] 🌳 is organized into a command surface and five runtime layers:
the `Host` layer that owns extension lifecycle, the `API` layer that presents
the `VS Code` facade, the `WASM` layer that runs guest modules, the `Transport`
layer that reaches [`Mountain`][Mountain] ⛰️, and the `Protocol` layer that
models the `Spine` connection. [`Common`][Common] 🧑🏻‍🏭, `Services`, `DevLog`,
`Metadata`, `Boundary` and `Assembly` support them.

```text
Configuration/Source/
+-- CLI/                 Root, Verb, Run, Version
+-- Binary/              Build/RuntimeBuild, Build/ServiceRegister, Main/Entry, Main/CLIArgs, BinaryConfig
+-- Host/
|   +-- Extension/       ExtensionHost, ExtensionManager
|   +-- Runtime/         Activation, Lifecycle, APIBridge
|   +-- Configuration/   Config, Concurrency
|   +-- Test/
+-- API/                 VSCode/, Types/, Utils/, VSCodeAPIVersion, IsAPIVersionSupported
+-- WASM/
|   +-- Engine/          Runtime, ModuleLoader, MemoryManager
|   +-- Bridge/          HostBridge, FunctionExport, EventDispatcher, GuestMemory
|   +-- Limit/, WASMStats/
+-- Transport/
|   +-- Strategy/        Transport, TransportStrategy, TransportType, Request, TransportMessage
|   +-- Channel/         gRPCTransport, IPCTransport, WASMTransport, MistTransport
|   +-- Factory/, TransportConfig/, Limit/
+-- Protocol/            SpineConnection, ProtocolConfig, MessageType, Constants, ProtocolError
+-- Common/              Error, Traits, Config, Utils
+-- Services/            ConfigurationService, Service, ServiceConfig
+-- DevLog.rs            dev_log!/otel_span!, NowNano, EmitOTLPSpan
+-- Assembly.rs, Boundary.rs, Metadata.rs, Init.rs, Template.rs, Version.rs, Library.rs, Main.rs
```

### Module Map 🗺️

| Path                                                                      | Purpose                                                                                                                  |
| ------------------------------------------------------------------------- | ------------------------------------------------------------------------------------------------------------------------ |
| `Configuration/Source/Library.rs`                                         | Crate root; declares the modules and denies `unsafe_code`                                                                |
| `Configuration/Source/Main.rs`                                            | Binary entry; initializes shared telemetry, parses the verb and dispatches                                               |
| `Configuration/Source/CLI/Root.rs`                                        | `clap` root parser named [`Grove`][Grove] 🌳 with one optional verb                                                      |
| `Configuration/Source/CLI/Verb.rs`                                        | Closed six-verb enum: `Standalone`, `Service`, `Host` (`grpc` + `wasm`, non-wasm32), `Validate`, `Build`, `List`         |
| `Configuration/Source/CLI/Run/Fn.rs`                                      | Exhaustive verb dispatch                                                                                                 |
| `Configuration/Source/CLI/Run/Modes/RunStandalone.rs`                     | Builds the standalone host, transport and WASI grants                                                                    |
| `Configuration/Source/CLI/Run/Modes/RunService.rs`                        | Registers with [`Mountain`][Mountain] ⛰️ and keeps running                                                               |
| `Configuration/Source/CLI/Run/Modes/RunValidation.rs`                     | Validates one extension manifest                                                                                         |
| `Configuration/Source/CLI/Run/Modes/RunBuild.rs`                          | Validates and copies a pre-built `WASM` module                                                                           |
| `Configuration/Source/CLI/Run/Modes/RunList.rs`                           | Lists discovered extensions                                                                                              |
| `Configuration/Source/Binary/Build/RuntimeBuild.rs`                       | Builds a host over a transport and live `WASM` runtime                                                                   |
| `Configuration/Source/Binary/Build/ServiceRegister.rs`                    | Sends `grove:registerService`, heartbeat and service queries to [`Mountain`][Mountain] ⛰️                                |
| `Configuration/Source/Binary/Main/Entry.rs`                               | Mode dispatch and validation, build and list helpers                                                                     |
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
| `Configuration/Source/API.rs`                                             | Supported API range and version check                                                                                    |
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

## Transports 🔗

```mermaid
graph LR
    CLI["Standalone --Transport"] --> gRPC["gRPCTransport<br/>Grove.GroveService/ExtensionAPICall"]
    CLI --> IPC["IPCTransport<br/>Unix socket / named pipe"]
    CLI --> WASM["WASMTransport<br/>direct module calls"]
    DEFAULT["Transport::default()"] -->|"grpc feature"| gRPC
    DEFAULT -->|"no grpc"| IPC
    FACTORY["Transport::Factory"] --> gRPC
    FACTORY --> IPC
    FACTORY --> WASM
    FACTORY -->|"websocket feature"| MIST["MistTransport<br/>JSON-RPC over WebSocket"]
    gRPC --> MOUNTAIN["Mountain"]
    IPC --> MOUNTAIN
    MIST --> MOUNTAIN
    WASM --> ENGINE["Wasmtime runtime"]
```

[`Grove`][Grove] 🌳 supports four transport strategies behind one
`TransportStrategy` trait:

| Strategy            | Feature gate         | Wire                                                                                                                                                                 | Use case                                          |
| ------------------- | -------------------- | -------------------------------------------------------------------------------------------------------------------------------------------------------------------- | ------------------------------------------------- |
| **gRPC**            | `grpc` (default)     | `tonic` HTTP/2 `Grove.GroveService/ExtensionAPICall`; correlation id echoed; `success` must be true                                                                  | Remote extension host / [`Mountain`][Mountain] ⛰️ |
| **IPC**             | Always compiled      | Unix socket `grove-ipc.sock` or Windows named pipe `\\.\pipe\grove-ipc`; 4-byte big-endian length + JSON `TransportMessage`; 64 MiB frame cap; one request in flight | Same-machine communication                        |
| **WASM**            | `wasm` (default)     | `module_id:function_name:base64_args`; calls a guest export; string and structured arguments need `memory` and `__grove_alloc`                                       | Direct in-process module calls                    |
| [**Mist**][Mist] 🌫️ | `websocket` (opt-in) | JSON-RPC over the [`Mist`][Mist] `WebSocket`; shared secret from `MountainWebSocketSecret`; 100/200/400/1000/2000 ms reconnect backoff; one retry                    | Event-driven Mountain/Sky traffic                 |

### Transport Selection 🎯

```rust
pub enum Enum {
    #[cfg(feature = "grpc")]
    gRPC(gRPCTransport::ChannelgRPCTransport),
    IPC(IPCTransport),
    #[cfg(feature = "wasm")]
    WASM(WASMTransportImpl),
    #[cfg(feature = "websocket")]
    WebSocket(MistTransport),
}
```

- `Transport::default()` builds a gRPC transport at `127.0.0.1:50050` (falling
  back to `0.0.0.0:50050`) when the `grpc` feature is enabled; without that
  feature it builds the platform IPC transport
- `Standalone --Transport` accepts `grpc`, `ipc` or `wasm`; any other value is
  refused
- `Transport::Factory` provides `CreateDefaultTransport`, `CreategRPCTransport`,
  `CreateIPCTransport`, `CreateWASMTransport` and `CreateWebSocketTransport`
- `gRPCTransport` does not apply `MaximumRetries` or `RetryDelay`; each request
  is attempted once so a retry cannot duplicate a non-idempotent API call
- `SendNoResponse` still awaits the unary gRPC acknowledgement because
  `Proto/Grove.proto` has no one-way RPC

---

## WASM Runtime ⚡

[`Grove`][Grove] 🌳 uses `Wasmtime` as its `WebAssembly` runtime:

| Component      | Detail                                                                                                                     |
| -------------- | -------------------------------------------------------------------------------------------------------------------------- |
| Engine         | `Wasmtime` with Cranelift; `optimized` selects `OptLevel::Speed` or `OptLevel::None`                                       |
| WASI           | `wasmtime-wasi` preview1; capability grants are denied by default                                                          |
| Memory         | `MemoryLimits` default: 512 MB max, 64 MB initial, table size 1024, 10 memories, 10 tables, 100 instances                  |
| Execution      | Fuel metering on by default; epoch ticker every 100 ms; `max_execution_time_ms` default 30000; `0` means unlimited         |
| Module loader  | File, memory and URL loading; content-hash cache; up to eight option-specific runtimes; lazy compilation is advisory       |
| Host functions | Registered through `HostBridge`; exported by `FunctionExport` to the `_host` linker module with the configured name prefix |

`WASMConfig::default()` uses `DefaultMemoryLimitMB` (512),
`DefaultMaxExecutionTimeMilliseconds` (30000), WASI on, fuel on, threads and
host memory off, and debug from `cfg!(debug_assertions)`. `Runtime::new` derives
initial memory as 75% of `memory_limit_mb`; the sandbox limits win when the two
differ.

### Sandbox Properties 🔒

| Property    | Setting                                                                                                                   |
| ----------- | ------------------------------------------------------------------------------------------------------------------------- |
| File system | WASI preview1 virtual filesystem; no preopens by default; `GrantWasiDir` / `--PreopenedDir` / `--PreopenedDirRw`          |
| Network     | Denied by default; `AllowWasiNetwork` / `--AllowNetwork` opts in                                                          |
| Environment | Denied by default; `GrantWasiEnv` / `--WasiEnv`; `InheritWasiEnv`, `InheritWasiArgs` and `InheritWasiStdio` are available |
| Process     | Wasmtime sandbox; no host process creation through the WASI preview1 grants                                               |
| Memory      | Isolated linear memory per module; `StoreLimits` from `MemoryLimits`; per-instance `MemoryManager` accounting             |
| CPU         | Fuel metering plus the epoch deadline (`max_execution_time_ms`, 100 ms tick)                                              |

`MemoryManager` is bookkeeping: it tracks allocations, applies its configured
accounting ceilings and records statistics, while `Wasmtime`'s `StoreLimits`
constrains the store's linear memory. `HostBridge` registers synchronous and
asynchronous host functions by name and marshals JSON through `Bytes` and
`wasmtime::Val`. `FunctionExport` builds a dynamic `FuncType` from the
registered signature and registers the wrapper through `Linker::func_new`.
`EventDispatcher` calls guest `on_event` and `on_request` exports on blocking
threads and frees buffers through `__grove_free` when the guest exports it.

### Host Function Bridge 🌉

```rust
let mut WASMConfig = WASMConfig::new(memory_limit_mb, max_execution_time_ms, wasi);

WASMConfig.GrantWasiDir(Host, Guest, false);
WASMConfig.GrantWasiEnv(Key, Value);
WASMConfig.AllowWasiNetwork();
```

- Strings, arrays and objects cross the guest boundary as an `i32` pointer to a
  `[u32 LE length][UTF-8 bytes]` buffer allocated through `__grove_alloc`
- A `ReturnType::String` wrapper returns an `i32` pointer to a length-prefixed
  guest string; without an allocator export the call traps
- `HostBridge` async callbacks use callback tokens and `oneshot` receivers;
  `FunctionExport` exports only synchronous registrations

---

## VS Code API Surface 📦

[`Grove`][Grove] 🌳 implements a `VS Code` API facade for `WASM` extensions and
dispatches built-in methods through `APIBridgeImpl`. Supported API versions are
`1.80.0` through `1.90.0`, currently `1.85.0`.

| Namespace                                                                                                | Coverage                      | Notes                                                                                                                     |
| -------------------------------------------------------------------------------------------------------- | ----------------------------- | ------------------------------------------------------------------------------------------------------------------------- |
| `vscode.commands`                                                                                        | Built-in                      | `registerCommand`, `registerTextEditorCommand`, `executeCommand`; registered commands route to the owning guest           |
| `vscode.window`                                                                                          | Built-in + handles            | Messages, quick input, output channels, terminals, webviews, tree views, status bar, progress and telemetry logger        |
| `vscode.workspace`                                                                                       | Built-in + transport          | `workspace.fs.*` round-trips to [`Mountain`][Mountain] ⛰️ `file:*` handlers; `encode`/`decode`; configuration and folders |
| `vscode.languages`                                                                                       | Built-in + provider callbacks | Provider registrations, diagnostic collections, hover and completion callbacks                                            |
| `vscode.env`                                                                                             | Built-in                      | App information, clipboard, `openExternal`, `asExternalUri` and telemetry logger                                          |
| `vscode.extensions`                                                                                      | Built-in                      | Extension namespace                                                                                                       |
| `vscode.tasks`, `debug`, `scm`, `comments`, `notebooks`, `lm`, `authentication`, `tests`, `chat`, `l10n` | Built-in                      | Namespace dispatch; some facade methods are id, label and handle-lifecycle forwards only                                  |

- Built-in calls are counted in `APIStats` (`total_calls`, `successful_calls`,
  `avg_latency_us`)
- Create and register built-ins return handle objects retained in the bridge;
  `api.dispose` or extension deactivation disposes them
- Event subscriptions fan out through `EventDispatcher`; provider callbacks
  reach the registering guest through `on_request`
- `workspace.getConfiguration` returns the cached section snapshot; custom
  handlers are synchronous
- Provider callbacks require the inbound transport to call
  `DispatchMountainProviderRequest` (or `ExtensionHost`'s equivalent); the
  `gRPC` transport carries guest-to-[`Mountain`][Mountain] ⛰️ calls only

---

## Extension Lifecycle 🔄

```text
1. ExtensionManager.LoadExtension(path)
    |  - reads package.json or manifest.json
    |  - derives the id from publisher.name
    |  - classifies WASM (extension.wasm), Native (Cargo.toml),
    |    JavaScript (main .js/.ts) or Unknown
    |  - extracts activation events, capabilities and dependencies
    v
2. ActivationEngine.activate(id)
    |  - parses activation events (*, onStartup, onCommand:, onLanguage:,
    |    workspaceContains:, onView:, onUri:, onFiles:, Custom)
    |  - acquires an activation permit bounded by HostConfig::ActivationConcurrency
    |  - WASM: ModuleLoader.LoadFromFile compiles; InstantiateCompiled creates
    |    the store, linker and instance on a blocking thread
    |  - calls the optional activate export () -> ()
    |  - registers the live guest with EventDispatcher
    |  - non-WASM extensions are deferred to the host (Cocoon/Node)
    v
3. Normal operation:
    |  - API calls pass through APIBridgeImpl
    |  - built-ins round-trip to Mountain through the transport
    |  - events reach the guest on_event export
    |  - provider callbacks reach the guest on_request export
    v
4. Deactivate:
    |  - removes the activation handler
    |  - unregisters the guest and drops its store and memory
    |  - sets extension state to Deactivated
    |  - purges API subscriptions, provider registrations, commands and handles
    v
5. Shutdown:
    |  - ExtensionHost moves through ShuttingDown to Terminated
    |  - logs deactivation, transport-close and runtime-shutdown errors
```

Host states are `Created`, `Ready`, `Running`, `ShuttingDown` and `Terminated`;
extension states are `Loaded`, `Activated`, `Deactivated` and `Error`.

---

## CLI and Modes 📟

[`Grove`][Grove] 🌳 exposes one closed verb enum and one exhaustive dispatcher.
A bare binary with no verb is refused.

| Verb         | Purpose                                                                                                                                                                                | Key flags                                                                                                                                                                                                                                                                                        |
| ------------ | -------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------- | ------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------ |
| `Standalone` | Build one host; with no `--Extension` it stays running until Ctrl+C, with an extension it loads, activates and returns                                                                 | `--Extension`, `--Transport` (`grpc`, `ipc`, `wasm`), `--gRPCAddress` (default `127.0.0.1:50051`), `--Wasi`, `--MemoryLimitMb` (512), `--MaxExecutionTimeMs` (30000), `--PreopenedDir`, `--PreopenedDirRw`, `--WasiEnv`, `--AllowNetwork`, `--CacheDir`, `--EnableCache`                         |
| `Service`    | Register with [`Mountain`][Mountain] ⛰️ and keep running                                                                                                                               | `--MountainAddress` (default `127.0.0.1:50050`), `--ServiceName`, `--AutoReconnect`                                                                                                                                                                                                              |
| `Host`       | Serve `GroveService` and `GroveEventStream` over tonic on `--ListenAddress`; an optional `--Extension` loads and activates at startup, Ctrl+C stops the server and shuts the host down | `--ListenAddress` (default `127.0.0.1:50051`), `--Transport` (`grpc`, `ipc`, `wasm`; outbound API peer), `--gRPCAddress`, `--Extension`, `--Wasi`, `--MemoryLimitMb`, `--MaxExecutionTimeMs`, `--PreopenedDir`, `--PreopenedDirRw`, `--WasiEnv`, `--AllowNetwork`, `--CacheDir`, `--EnableCache` |
| `Validate`   | Validate an extension manifest without activating it                                                                                                                                   | `--ManifestPath` (required), `--Detailed`                                                                                                                                                                                                                                                        |
| `Build`      | Validate and copy a pre-built `.wasm` module; it does not invoke `rustc` or `cargo`                                                                                                    | `--Source`, `--Output`, `--OptLevel` (default `3`), `--Target`                                                                                                                                                                                                                                   |
| `List`       | Discover extensions from the configured discovery paths and report them as inactive                                                                                                    | `--Detailed`                                                                                                                                                                                                                                                                                     |

- Every verb carries `--Verbose`/`-v` (repeatable; `0` = WARN, `1` = INFO, `2` =
  DEBUG, `3+` = TRACE) and `--LogFormat plain|json` (default `plain`)
- The `--Transport` parser default is `wcs`, which the mode refuses; pass
  `--Transport grpc`, `ipc` or `wasm` explicitly
- `Build`'s `--OptLevel` and `--Target` are accepted but unused; the verb reads
  the `.wasm` source, compiles it with `WASMRuntime::CompileModule`, copies the
  bytes to `--Output` and returns the measured compile time
- `List` creates a fresh manager over the default discovery paths and reports
  discovery state only; it does not query a running host's activation state
- `Service` sends `grove:registerService`; `--AutoReconnect` is accepted but the
  current registration path does not re-establish a dropped connection

---

## Feature Gates 🚩

[`Grove`][Grove] 🌳's `Cargo` features control compiled transport and runtime
code:

| Feature     | Default | Description                                                                   |
| ----------- | ------- | ----------------------------------------------------------------------------- |
| `grpc`      | Yes     | gRPC transport (`tonic`, `prost`, `tonic-prost`) and `GroveService` bindings  |
| `wasm`      | Yes     | `Wasmtime` runtime (`wasmtime`, `wasmtime-wasi`, `reqwest`) and `WASM` module |
| `websocket` | No      | [`Mist`][Mist] 🌫️ `WebSocket` JSON-RPC transport                              |

- `default = ["grpc", "wasm"]`
- IPC transport is always compiled; gRPC and WASM variants are feature-gated;
  the `WebSocket` variant exists only with `websocket`
- The `WASM` module is declared with `#[cfg(feature = "wasm")]` in `Library.rs`
- [`Mountain`][Mountain] ⛰️ carries a tier-gating `grove` feature and a
  [`Grove`][Grove] 🌳 integration test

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

- [DeepDive][DeepDive] - module contracts, activation and data flow
- [README][README] - Element index, current shape and source map
- [Common][CommonArchitecture] 🧑🏻‍🏭 - shared traits and `ActionEffect` system
- [Mountain][MountainArchitecture] ⛰️ - main backend ([`Grove`][Grove] 🌳
  integration)
- [Cocoon][CocoonArchitecture] 🦋 - primary extension host (`Node.js`)
- [Vine][VineArchitecture] 🌿 - gRPC contract (loopback, token, optional TLS)
- [InterComponentProtocol][InterComponentProtocol] - `gRPC` protocol
  specification
- [RustInfrastructure][RustInfrastructure] - `Rust` backend components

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
