# **Grove**

**Plane / Owner** - Product plane, owner `Grove`: consumes observed/classified
`RouteState` rows and generated contracts; never reads `Research/Keys`, driver
crates or `Research/` artifacts; boundary audited by `Maintain::Boundary`
(`MaintainBoundary` / `ElementBoundary` gates).

<table>
	<tr>
		<td>
			<a href="https://GitHub.Com/CodeEditorLand/Grove" target="_blank">
				<picture>
					<source media="(prefers-color-scheme: dark)" srcset="https://img.shields.io/github/last-commit/CodeEditorLand/Grove?label=Update&color=black&labelColor=black&logoColor=white&logoWidth=0" />
					<source media="(prefers-color-scheme: light)" srcset="https://img.shields.io/github/last-commit/CodeEditorLand/Grove?label=Update&color=white&labelColor=white&logoColor=black&logoWidth=0" />
					<img src="https://img.shields.io/github/last-commit/CodeEditorLand/Grove?label=Update&color=black&labelColor=black&logoColor=white&logoWidth=0" alt="Update" title="Update" />
				</picture>
			</a>
			<br />
			<a href="https://GitHub.Com/CodeEditorLand/Grove" target="_blank">
				<picture>
					<source media="(prefers-color-scheme: dark)" srcset="https://img.shields.io/github/issues/CodeEditorLand/Grove?label=Issue&color=black&labelColor=black&logoColor=white&logoWidth=0" />
					<source media="(prefers-color-scheme: light)" srcset="https://img.shields.io/github/issues/CodeEditorLand/Grove?label=Issue&color=white&labelColor=white&logoColor=black&logoWidth=0" />
					<img src="https://img.shields.io/github/issues/CodeEditorLand/Grove?label=Issue&color=black&labelColor=black&logoColor=white&logoWidth=0" alt="Issue" title="Issue" />
				</picture>
			</a>
		</td>
		<td>
			<a href="https://github.com/CodeEditorLand/Grove" target="_blank">
				<picture>
					<source media="(prefers-color-scheme: dark)" srcset="https://img.shields.io/github/stars/CodeEditorLand/Grove?style=flat&label=Star&logo=github&color=black&labelColor=black&logoColor=white&logoWidth=0" />
					<source media="(prefers-color-scheme: light)" srcset="https://img.shields.io/github/stars/CodeEditorLand/Grove?style=flat&label=Star&logo=github&color=white&labelColor=white&logoColor=black&logoWidth=0" />
					<img src="https://img.shields.io/github/stars/CodeEditorLand/Grove?style=flat&label=Star&logo=github&color=black&labelColor=black&logoColor=white&logoWidth=0" alt="Star" title="Star" />
				</picture>
			</a>
			<br />
			<a href="https://GitHub.Com/CodeEditorLand/Grove" target="_blank">
				<picture>
					<source media="(prefers-color-scheme: dark)" srcset="https://img.shields.io/github/downloads/CodeEditorLand/Grove/total?label=Download&color=black&labelColor=black&logoColor=white&logoWidth=0" />
					<source media="(prefers-color-scheme: light)" srcset="https://img.shields.io/github/downloads/CodeEditorLand/Grove/total?label=Download&color=white&labelColor=white&logoColor=black&logoWidth=0" />
					<img src="https://img.shields.io/github/downloads/CodeEditorLand/Grove/total?label=Download&color=black&labelColor=black&logoColor=white&logoWidth=0" alt="Download" title="Download" />
				</picture>
			</a>
		</td>
	</tr>
</table>

The Native `Rust`/`WebAssembly` Extension Host for Land 🏞️

> **`VS Code` extensions run with full `Node.js` capabilities in a shared
> process. A malicious or buggy extension can access any file, make any network
> request, and read another extension's state. The extension sandbox is a policy
> document, not a technical boundary.**

_"An extension can only touch what you explicitly grant. The sandbox is
capability-based, not a policy."_

[![License: CC0-1.0](https://img.shields.io/badge/License-CC0_1.0-lightgrey.svg)](https://github.com/CodeEditorLand/Grove/tree/Current/LICENSE)
[<img src="https://editor.land/Image/Rust.svg" width="14" alt="Rust" />](https://www.rust-lang.org/)
[![Rust Version](https://img.shields.io/badge/Rust-1.85+-blue.svg)](https://www.rust-lang.org/)
[<img src="https://editor.land/Image/Rust.svg" width="14" alt="Rust" />](https://www.rust-lang.org/)
[![Edition](https://img.shields.io/badge/Edition-2024-blue.svg)](https://doc.rust-lang.org/edition-guide/rust-2024/index.html)
[![WebAssembly](https://img.shields.io/badge/WebAssembly-WASM-blue.svg)](https://webassembly.org/)
[![WASMtime Version](https://img.shields.io/badge/WASMtime-v52-blue.svg)](https://wasmtime.dev/)

**[Rust API Documentation](https://rust.documentation.grove.editor.land/)** 📖

---

## Overview 📋

**Grove** 🌳 is the native `Rust`/`WebAssembly` extension host for the
**Land** 🏞️ Code Editor. It runs `Rust` and `WASM`-compiled `VS Code`
extensions, complementing **Cocoon** 🦋, which runs `Node.js` extensions. Grove
supports `gRPC`, `IPC`, direct `WASM` and `Mist` `WebSocket` transports. It
implements the `VS Code` API surface for versions 1.80.0 to 1.90.0, currently
1.85.0.

For **Land** 🏞️ users, Grove adds a native path for extensions that need more
than the `Node.js` host provides. Each extension runs in a `WASMtime` sandbox
with memory and time limits. It can only use the capabilities it is granted.
Extensions keep the `VS Code` API surface, so they can move between hosts.

`VS Code` extensions run with full `Node.js` capabilities in a shared process. A
malicious or buggy extension can access any file, make any network request, and
read another extension's state. Grove enforces sandboxing in the `WASMtime`
runtime: an extension can only touch what you explicitly grant.

**Grove is engineered to:**

1. **Provide Native Extension Hosting** - Execute `Rust` extensions and
   `WebAssembly` modules through the `WASMtime` engine and the `ExtensionHost`
   lifecycle.
2. **Enable Secure Sandboxing** - Isolate untrusted extensions using `WASMtime`
   with configurable memory limits, execution deadlines and explicit host
   functions.
3. **Support Multiple Transports** - Communicate with `Mountain` ⛰️ via `gRPC`,
   `IPC`, `WASM` host functions, or the `Mist` WebSocket transport.
4. **Maintain Cocoon Compatibility** - Share the same `VS Code` API surface and
   activation semantics so extensions can move between the `Node.js` and native
   hosting environments.

---

## Key Features 🔐

- **`WASM` Runtime Integration.**

    Extensions run in a `WASMtime` sandbox with a default 512 MB memory limit
    and 30 s execution deadline. Host functions are registered explicitly.
    `WASMConfig` exposes memory limit, max execution time, WASI, debug, threads,
    host-memory and fuel flags; `MemoryLimits` defaults to 512 MB max / 64 MB
    initial, table size 1024, 10 memories, 10 tables and 100 instances, and the
    runtime ticks epochs every 100 ms (falling back to fuel-only without a tokio
    runtime).

- **Multiple Transport Strategies.**

    Grove can reach **Mountain** ⛰️ over `gRPC`, `IPC`, direct `WASM` calls, or
    the **Mist** 🌫️ `WebSocket` transport behind the `websocket` feature.

- **Standalone Binary and Modes.**

    The `Grove` binary exposes `Standalone`, `Service`, `Validate`, `Build` and
    `List` modes. Standalone mode can load one extension with its own limits.

- **Cross-Platform.**

    Runs on `macOS`, `Linux` and `Windows`. Local `IPC` uses a Unix socket on
    Unix and a named pipe on `Windows`.

- **`VS Code` API Compatibility.**

    Implements the `VS Code` extension API for native extensions. Supported API
    versions are 1.80.0 to 1.90.0, currently 1.85.0. The API tree covers
    authentication, chat, commands, comments, debug, extensions, l10n, language,
    lm, notebooks, SCM, tasks, terminal, testing, webview, window and workspace
    namespaces. `l10n` exposes `t` with positional `{n}` substitution, a
    synthesized `bundle` (`contents` empty, `uri` from `VSCODE_L10N_URI`) and
    `uri`; it does not load `.l10n.json` from disk. `workspace.fs` maps to the
    real Mountain `file:*` handlers (`file:read`, `file:write`, `file:stat`,
    `file:readdir`, `file:mkdir`, `file:delete`, `file:rename`, `file:copy`),
    `workspace.encode`/`decode` fall back to local codecs for UTF-8, UTF-16,
    base64 and hex, and create/register built-ins return handle objects whose
    `Disposable` is retained and released through `api.dispose` or extension
    deactivation. `window.state`/`activeColorTheme` read `nativeHost:*` and
    `themes:getActive`, quick input forwards item/options objects, command
    registrations route to the owning guest, and event subscriptions fan out
    through `EventDispatcher` with deactivate cleanup. Per-object handles expose
    `window.outputChannel.*`, `window.terminal.*`, `window.webviewPanel.*`,
    `window.treeView.*`, `window.quickPick.*`, `window.inputBox.*`,
    `window.statusBarItem.*` and `languages.diagnosticCollection.*`; telemetry
    logger handles expose `logUsage`/`logError`/`entries`, and `l10n` loads a
    JSON bundle from `VSCODE_L10N_BUNDLE` (or a `file://` `VSCODE_L10N_URI`)
    when available.

- **Secure by Default.**

    Unsafe code is denied at the crate root. Each extension runs in a `WASMtime`
    sandbox with explicit host functions and configurable limits.

- **`Spine` Protocol.**

    Grove models the `Spine` connection to **Mountain** ⛰️ with connection
    state, heartbeats and metrics. The protocol defaults to version 1.0.0 at
    `127.0.0.1:50050`, with a 5 s connect timeout, 30 s heartbeat and 8 KiB
    buffer.

- **Development Logging and Telemetry.**

    Development logs are tag-filtered by area, such as `grove`, `wasm`,
    `transport` and `extensions`. Debug builds can export OTLP spans, and the
    binary initializes shared telemetry at boot.

- **Element Assembly.**

    Grove's Element assembly declares `Module`, `WASMRuntime`, `ExtensionHost`,
    `Transport` and `Policy` materials. It requires a socket and provides the
    extension-host capability.

---

## Core Architecture Principles 🏗️

| Principle                 | Description                                                                                                                             | Key Components                                                                                                                                          |
| ------------------------- | --------------------------------------------------------------------------------------------------------------------------------------- | ------------------------------------------------------------------------------------------------------------------------------------------------------- |
| **Security First**        | Isolate extensions in `WASMtime` with configurable memory and execution limits; unsafe code is denied at the crate level.               | `WASM::Engine::Runtime`, `WASM::Engine::MemoryManager`, `WASM::Bridge::HostBridge`, `WASM::Bridge::FunctionExport`                                       |
| **Transport Agnosticism** | Multiple communication strategies behind one `TransportStrategy` trait so deployment choice is a configuration flag, not a code change. | `Transport::Strategy::TransportStrategy`, `Transport::Channel::GRPCTransport`, `Transport::Channel::IPCTransport`, `Transport::Channel::WASMTransport`, `Transport::Channel::MistTransport` |
| **API Surface Parity**    | Implement the `VS Code` extension API (`vscode.d.ts`) so extensions port between `Cocoon` 🦋 and `Grove` 🌳.                            | `API::VSCode`, `API::Types`, `Host::Runtime::APIBridge`, `Host::Runtime::Activation`                                                                     |
| **Composability**         | Modular separation of host core, `WASM` runtime, transport layer and protocol handling; each module compiles and tests independently.   | `Host::*`, `WASM::*`, `Transport::*`, `Protocol::*`, `API::*`                                                                                           |
| **Feature-Gated Edges**   | `gRPC`, `WASM` and `Mist` are Cargo features so a standalone or minimal build does not pull unused runtimes.                            | `Cargo.toml`, `Transport::Channel::MistTransport`, `WASM::*`, `DevLog`                                                                                  |

---

## System Architecture 🏗️

```mermaid
graph LR
    classDef grove     fill:#d0d8ff,stroke:#4a6fa5,stroke-width:2px,color:#001050;
    classDef mountain  fill:#f0d0ff,stroke:#9b59b6,stroke-width:2px,color:#2c0050;
    classDef wasm      fill:#d4f5d4,stroke:#27ae60,stroke-width:2px,color:#0a3a0a;
    classDef transport fill:#fff3c0,stroke:#f39c12,stroke-width:1px,stroke-dasharray:5 5,color:#5a3e00;
    classDef cocoon    fill:#cce8ff,stroke:#2980b9,stroke-width:1px,stroke-dasharray:5 5,color:#003050;

    subgraph GROVE["Grove 🌳 - Rust/WASM Extension Host"]
        direction TB
        subgraph BIN["Binary/ - Entry and Build"]
            Entry["Main::Entry + CLIArgs 🚀"]:::grove
            RuntimeBuild["Build::RuntimeBuild 🏗️"]:::grove
            ServiceReg["Build::ServiceRegister"]:::grove
        end
        subgraph HOST["Host/ - Extension Lifecycle"]
            ExtHost["ExtensionHost.rs 🏡 controller"]:::grove
            ExtMgr["ExtensionManager.rs 🔍 discovery"]:::grove
            Activation["Activation/ ⚡ events + engine"]:::grove
            Lifecycle["Lifecycle/ 🔄 state machine"]:::grove
            APIBridge["APIBridge.rs 🌉 API call bridge"]:::grove
            HostCfg["Config.rs + Concurrency.rs"]:::grove
            ExtHost --> ExtMgr --> Activation --> Lifecycle
            Activation --> APIBridge
            HostCfg --> ExtHost
        end
        subgraph API["API/ - VS Code API Surface"]
            VSCode["VSCode/ 📋 typed wrappers"]:::grove
            Types["Types/ 🧱 value types"]:::grove
            APIBridge --> VSCode --> Types
        end
        subgraph WASM_RT["WASM/ - WASMtime Runtime"]
            WASMRuntime["Runtime.rs 🚀 engine + store + epoch"]:::wasm
            ModLoader["ModuleLoader.rs 📦 compile + instantiate"]:::wasm
            MemMgr["MemoryManager.rs 📏 limits + tracking"]:::wasm
            HostBridge["HostBridge.rs 🔗 host↔guest calls"]:::wasm
            FuncExport["FunctionExport.rs 🧩 host registry"]:::wasm
            WASMRuntime --> ModLoader
            ModLoader --> MemMgr
            WASMRuntime --> HostBridge
            HostBridge --> FuncExport
        end
        subgraph TRANSPORT["Transport/ - Strategy Pattern"]
            Strategy["Strategy.rs - TransportStrategy + enum"]:::transport
            gRPC["GRPCTransport.rs"]:::transport
            IPC["IPCTransport.rs"]:::transport
            WASMTrans["WASMTransport.rs"]:::transport
            MistTrans["MistTransport.rs 💬 websocket feature"]:::transport
            Strategy --- gRPC
            Strategy --- IPC
            Strategy --- WASMTrans
            Strategy --- MistTrans
        end
        subgraph PROTO["Protocol/"]
            Spine["Protocol.rs 🦴 SpineConnection + ProtocolConfig"]:::grove
        end
        subgraph SUPPORT["Services + Common + DevLog"]
            ConfigSvc["ConfigurationService / Service / ServiceConfig"]:::grove
            DevLog["DevLog.rs 📝 Trace tags + OTLP spans"]:::grove
        end

        Entry --> RuntimeBuild --> ExtHost
        ExtHost --> WASMRuntime
        HostBridge --> Strategy
        Spine --> gRPC
        ServiceReg --> Spine
        ExtHost -. uses .-> ConfigSvc
        Entry -. logs .-> DevLog
    end

    subgraph MOUNTAIN["Mountain ⛰️"]
        VineGRPC["gRPC / Spine endpoint 🌿"]:::mountain
    end

    subgraph COCOON["Cocoon 🦋 complementary host"]
        CocoonRef["Node.js extension host same vscode API surface"]:::cocoon
    end

    gRPC -- gRPC :50051 / Protocol default :50050 --> VineGRPC
    IPC -- Unix socket / named pipe --> VineGRPC
    MistTrans -. WebSocket JSON-RPC .-> VineGRPC
    APIBridge -. shares API surface .-> CocoonRef
```

**Connection paths:**

| Path                              | Protocol / Mechanism                                               | Use Case                                                 |
| --------------------------------- | ------------------------------------------------------------------ | -------------------------------------------------------- |
| Grove 🌳 → Mountain ⛰️ via `gRPC` | `tonic` HTTP/2; CLI `--grpc-address` defaults to `127.0.0.1:50051` | Distributed deployment, remote extensions                |
| Grove → Mountain via `IPC`        | Unix domain socket `grove-ipc.sock` or `Windows` named pipe        | Local single-machine communication                       |
| Grove → Mountain via `Mist` 🌫️    | JSON-RPC over `Mist` WebSocket (`websocket` feature)               | Event-driven, decoupled workflows                        |
| Grove → Cocoon 🦋                 | Shared `VS Code` API surface                                       | Extension portability between native and `Node.js` hosts |
| Extension → `WASMtime`            | `WASM` host functions via `HostBridge` / `FunctionExport`          | Sandboxed extension execution                            |
| `APIBridge` → `API/VSCode`        | Direct call                                                        | Typed `VS Code` API wrappers                             |
| `DevLog` → `Console::Telemetry`   | Debug-only `OTLP` span export                                      | Local trace visibility (`127.0.0.1:4318`)                |
| `Binary` → `RuntimeBuild`         | Library call with `WASMConfig` limits                              | Host construction for standalone and service modes       |

---

## Key Components 🧩

| Component             | Path                                                    | Description                                                                                                                                                                        |
| --------------------- | ------------------------------------------------------- | ---------------------------------------------------------------------------------------------------------------------------------------------------------------------------------- |
| Library Root          | `Configuration/Source/Library.rs`                       | Module index, crate attributes and version metadata.                                                                                                                               |
| Main                  | `Configuration/Source/Main.rs`                          | `clap` binary with `standalone`, `service`, `validate`, `build` and `list` subcommands.                                                                                            |
| Assembly              | `Configuration/Source/Assembly.rs`                      | `Composite::Element_Assembly!` declaration (materials, requires, provides).                                                                                                        |
| Template Lexeme       | `Configuration/Source/Template.rs`                      | Local `G!` lexeme declaration (`L! { local G }`).                                                                                                                                  |
| DevLog                | `Configuration/Source/DevLog.rs`                        | `dev_log!`, `otel_span!`, `NowNano` and `EmitOTLPSpan` through `Console::Telemetry`.                                                                                               |
| Build Script          | `Configuration/Build.rs`                                | `vergen` metadata, `tonic-prost-build` proto compilation and WASM build flags.                                                                                                     |
| ExtensionHost         | `Configuration/Source/Host/ExtensionHost.rs`            | Main controller (`ExtensionHostImpl`) managing host state, config, transport, extension manager, activation engine and WASM runtime.                                               |
| ExtensionManager      | `Configuration/Source/Host/ExtensionManager.rs`         | Extension discovery, manifest loading, state and statistics (`ExtensionManagerImpl`, `ExtensionInfo`, `ExtensionType`, `ExtensionState`).                                          |
| Activation            | `Configuration/Source/Host/Activation/`                 | Activation engine, events, handlers, context, records, reports, errors, results and `WildMatch`.                                                                                   |
| Lifecycle             | `Configuration/Source/Host/Lifecycle/`                  | Lifecycle manager, state, events, event handler and event record.                                                                                                                  |
| APIBridge             | `Configuration/Source/Host/APIBridge.rs`                | Receives `APICallRequest` values from extensions and returns `APICallResponse` values.                                                                                             |
| Host Config           | `Configuration/Source/Host/Config.rs`                   | `HostConfig` (extension capacity, lazy activation, hot reload, discovery paths, API logging) and activation concurrency clamping.                                                  |
| Concurrency           | `Configuration/Source/Host/Concurrency.rs`              | Concurrency ceiling (`MaxConcurrentActivations`) for guest activation.                                                                                                             |
| VSCode API            | `Configuration/Source/API/VSCode/`                      | Typed wrappers for `VSCodeAPI`, `Window`, `Workspace`, `WorkspaceConfiguration`, `CommandNamespace`, `LanguageNamespace`, `ExtensionNamespace`, `Environment`, providers and more. |
| API Types             | `Configuration/Source/API/Types/`                       | Shared API value types (`CompletionItem`, `Diagnostic`, `Location`, `Position`, `Range`, `TextEdit`, `WorkspaceEdit`, ...).                                                        |
| API Version Gate      | `Configuration/Source/API.rs`                           | Supported API range (`1.80.0`-`1.90.0`, current `1.85.0`) and `IsAPIVersionSupported`.                                                                                             |
| WASM Runtime          | `Configuration/Source/WASM/Runtime.rs`                  | `WASMtime` engine and store, epoch ticker, fuel metering configuration and execution deadline.                                                                                     |
| ModuleLoader          | `Configuration/Source/WASM/ModuleLoader.rs`             | `WASM` module compilation and instantiation.                                                                                                                                       |
| MemoryManager         | `Configuration/Source/WASM/MemoryManager.rs`            | Configurable memory limits, allocation tracking and statistics.                                                                                                                    |
| HostBridge            | `Configuration/Source/WASM/HostBridge.rs`               | Host-to-`WASM` function call dispatch, typed signatures and bridge errors.                                                                                                         |
| FunctionExport        | `Configuration/Source/WASM/FunctionExport.rs`           | `HostFunctionRegistry` for host functions exported to guest modules.                                                                                                               |
| Transport Strategy    | `Configuration/Source/Transport/Strategy.rs`            | `TransportStrategy` trait, `TransportType`, `TransportStats`, `TransportConfig` and the `Transport` enum.                                                                          |
| gRPC Transport        | `Configuration/Source/Transport/GRPCTransport.rs`       | Lazily connected `tonic` channel to `Mountain` or another gRPC service.                                                                                                            |
| IPC Transport         | `Configuration/Source/Transport/IPCTransport.rs`        | Unix domain socket or `Windows` named pipe transport.                                                                                                                              |
| WASM Transport        | `Configuration/Source/Transport/WASMTransport.rs`       | Direct `WASM` module communication through the runtime, bridge and memory manager.                                                                                                 |
| Mist Transport        | `Configuration/Source/Transport/MistTransport.rs`       | JSON-RPC over `Mist` WebSocket (`websocket` feature) with shared-secret auth and reconnect backoff.                                                                                |
| Transport Config      | `Configuration/Source/Transport.rs`                     | Transport module map, `TransportConfig`, timeouts and `Create*Transport` helpers.                                                                                                  |
| Protocol              | `Configuration/Source/Protocol.rs`                      | `SpineConnection`, `ProtocolConfig`, `MessageType`, `ProtocolError` and heartbeat/metrics types.                                                                                   |
| Configuration Service | `Configuration/Source/Services/ConfigurationService.rs` | Extension-level configuration service.                                                                                                                                             |
| Service Trait         | `Configuration/Source/Services/Service.rs`              | `Service` trait (`name`, `start`, `stop`, `IsRunning`).                                                                                                                            |
| Service Config        | `Configuration/Source/Services/ServiceConfig.rs`        | Service enable flag and name record.                                                                                                                                               |
| Common Traits         | `Configuration/Source/Common/Traits.rs`                 | Extension context, metadata, configuration, lifecycle, serialization and observability traits.                                                                                     |
| Common Error          | `Configuration/Source/Common/Error.rs`                  | `GroveError` and `GroveResult` error types.                                                                                                                                        |
| Runtime Build         | `Configuration/Source/Binary/Build/RuntimeBuild.rs`     | Builds `ExtensionHostImpl` from a transport and live `WASMRuntime` with CLI limits.                                                                                                |
| Service Register      | `Configuration/Source/Binary/Build/ServiceRegister.rs`  | Registers Grove with `Mountain` in service mode.                                                                                                                                   |
| CLI Args              | `Configuration/Source/Binary/Main/CLIArgs.rs`           | Standalone mode, extension path, transport, gRPC/Mountain addresses, WASI, memory and execution limits.                                                                            |
| Entry                 | `Configuration/Source/Binary/Main/Entry.rs`             | Standalone, service and validate mode dispatch, extension validation and host lifecycle.                                                                                           |
| Element Card          | `Source/Template.rs`                                    | Index-card renderer for the Element (`🌳`).                                                                                                                                        |

---

## Project Structure 🗺️

```text
Element/Grove/
├── Configuration/
│   ├── Build.rs                       # Build script (vergen, proto, WASM flags)
│   └── Source/
│       ├── Library.rs                 # Crate root and module index
│       ├── Main.rs                    # clap binary (standalone/service/validate/build/list)
│       ├── Assembly.rs                # Composite Element assembly declaration
│       ├── Template.rs                # Local G! lexeme
│       ├── DevLog.rs                  # dev_log!/otel_span! macros
│       ├── API.rs
│       │   ├── Types.rs + Types/      # CompletionItem, Diagnostic, Position, Range, TextEdit, WorkspaceEdit, ...
│       │   └── VSCode.rs + VSCode/    # VSCodeAPI, Window, Workspace, CommandNamespace, LanguageNamespace, ...
│       ├── Binary.rs
│       │   ├── Build/{RuntimeBuild,ServiceRegister}.rs
│       │   └── Main/{CLIArgs,Entry,MainResult,Test}.rs
│       ├── Common.rs
│       │   ├── Error.rs               # GroveError / GroveResult
│       │   └── Traits.rs              # Extension context, metadata, lifecycle traits
│       ├── Host.rs
│       │   ├── ExtensionHost.rs       # ExtensionHostImpl
│       │   ├── ExtensionManager.rs    # ExtensionManagerImpl
│       │   ├── APIBridge.rs           # APICallRequest / APICallResponse
│       │   ├── Config.rs              # HostConfig
│       │   ├── Concurrency.rs         # MaxConcurrentActivations
│       │   ├── Activation.rs + Activation/  # Engine, events, handlers, context, records, reports, WildMatch
│       │   ├── Lifecycle.rs + Lifecycle/    # Manager, state, events, handler, record
│       │   └── Test.rs
│       ├── Protocol.rs                # SpineConnection, ProtocolConfig, MessageType, ProtocolError
│       ├── Services.rs
│       │   ├── ConfigurationService.rs
│       │   ├── Service.rs
│       │   ├── ServiceConfig.rs
│       │   └── Test.rs
│       ├── Transport.rs
│       │   └── Transport/
│       │       ├── Strategy.rs        # TransportStrategy trait + Transport enum
│       │       ├── GRPCTransport.rs
│       │       ├── IPCTransport.rs
│       │       ├── WASMTransport.rs
│       │       └── MistTransport.rs   # websocket feature
│       └── WASM.rs
│           └── WASM/
│               ├── Runtime.rs         # WASMtime engine/store + epoch
│               ├── ModuleLoader.rs
│               ├── MemoryManager.rs
│               ├── HostBridge.rs
│               └── FunctionExport.rs
├── Proto/
│   └── Grove.proto                    # GroveService gRPC definition
├── Documentation/
│   ├── GitHub/{Architecture,DeepDive}.md
│   └── Rust/                          # Cargo doc output
├── Source/
│   └── Template.rs                    # Element index card
├── Test/
│   └── Assembly.rs                    # Element assembly declaration test
├── Cargo.toml
├── CHANGELOG.md
├── LICENSE
└── README.md
```

---

## In the Land Project 🔌

Grove serves as the native `Rust`/`WASM` extension host alongside `Cocoon` 🦋
(the `Node.js` host). Together they provide the two execution environments for
the Land 🏞️ editor's extension system:

| Host          | Language                   | Runtime         | Sandboxing                |
| ------------- | -------------------------- | --------------- | ------------------------- |
| **Grove** 🌳  | `Rust`, `WASM`             | `WASMtime`      | Capability-based sandbox  |
| **Cocoon** 🦋 | `TypeScript`, `JavaScript` | `Node.js` child | Child-process supervision |

Grove communicates with `Mountain` ⛰️ via `gRPC` (CLI `--grpc-address` default
`127.0.0.1:50051`, Protocol endpoint default `127.0.0.1:50050`), `IPC` (Unix
socket or `Windows` named pipe), or the `Mist` 🌫️ WebSocket transport for
event-driven workflows. It shares the same `VS Code` API surface as `Cocoon`,
enabling extension porting between the `Node.js` and native hosting
environments.

The `Transport::Strategy::Transport` enum abstracts all communication strategies
behind one interface, allowing deployment flexibility - standalone process,
distributed via `gRPC`, or integrated with `Mountain`'s `Spine` protocol.

### Integration 🔗

| Consumer            | How Grove is Used                                                                                                                     |
| ------------------- | ------------------------------------------------------------------------------------------------------------------------------------- |
| **Mountain** ⛰️     | Connects via the `GroveService` gRPC protocol (`Proto/Grove.proto`), `IPC`, or `Mist`; default service address `127.0.0.1:50050`.     |
| **Common** 🧩       | Supplies shared telemetry (`Common::Telemetry`), DTO/error conventions and workspace vocabulary; Grove initializes telemetry at boot. |
| **Cocoon** 🦋       | Complementary `Node.js` host sharing the `VS Code` API surface and activation semantics.                                              |
| **Mist** 🌫️         | WebSocket JSON-RPC transport behind the `websocket` feature with shared-secret auth and reconnect backoff.                            |
| **WASM extensions** | Compiled extensions run in the `WASMtime` runtime through `ModuleLoader`, `MemoryManager` and `HostBridge`.                           |

---

## Getting Started 🚀

### Prerequisites 📦

- **Rust** 1.85 or later (edition 2024; the workspace pins a nightly toolchain
  with `rustfmt`, `clippy` and `rust-src`)
- Protocol Buffer compiler (`protoc`) for `Proto/Grove.proto` compilation when
  the `grpc` feature is enabled
- For `WASM` builds: `rustup target add wasm32-wasi`

### Build for Native 📦

```bash
cd Element/Grove
cargo build --release
```

### Build for WASM 📦

```bash
cd Element/Grove
cargo build --target wasm32-wasi --release
```

### Build with Features 📦

```bash
# WASM + gRPC (default)
cargo build --release

# WASM only
cargo build --release --no-default-features --features wasm

# gRPC only
cargo build --release --no-default-features --features grpc
```

### Available Features ⚙️

| Feature     | Description                                                  |
| ----------- | ------------------------------------------------------------ |
| `default`   | Enables `grpc` and `wasm`                                    |
| `grpc`      | `gRPC` transport support (`tonic` + `prost`)                 |
| `wasm`      | `WebAssembly` runtime support (`wasmtime` + `wasmtime-wasi`) |
| `websocket` | `Mist` pub/sub `WebSocket` transport (`MistTransport`)       |

### Test 🧪

```bash
# Unit tests and the Element assembly declaration test
cargo test -p Grove

# Assembly test only
cargo test -p Grove --test Assembly
```

### CLI 📟

```bash
# Standalone host (optionally load and activate one extension)
cargo run -p Grove -- Standalone \
  --Extension /path/to/extension \
  --Transport wasm \
  --MemoryLimitMb 512 \
  --MaxExecutionTimeMs 30000 \
  --Wasi \
  --PreopenedDir /host/data=/guest/data \
  --WasiEnv MODE=production \
  --AllowNetwork \
  --CacheDir ~/.cache/grove \
  --EnableCache

# Service mode connected to Mountain
cargo run -p Grove -- Service --MountainAddress 127.0.0.1:50050

# Validate an extension manifest
cargo run -p Grove -- Validate --ManifestPath /path/to/extension/package.json

# Validate and place a pre-built WASM module
cargo run -p Grove -- Build --Source /path/to/src --Output module.wasm --OptLevel 3

# List discovered extensions
cargo run -p Grove -- List
```

Every verb also accepts `--Verbose` (`-v`, repeatable) and
`--LogFormat plain|json`.

### As a Library 📦

```rust
use std::path::PathBuf;

use Grove::Host::Extension::ExtensionHost::ExtensionHostImpl;
use Grove::Transport::Strategy::Transport;

#[tokio::main]
async fn main() -> anyhow::Result<()> {
    let Host = ExtensionHostImpl::new(Transport::default()).await?;
    let ExtensionID = Host.LoadExtension(&PathBuf::from("/path/to/extension")).await?;
    Host.activate(&ExtensionID).await?;
    Ok(())
}
```

### Key Dependencies 🧩

| Crate                                     | Purpose                                                             |
| ----------------------------------------- | ------------------------------------------------------------------- |
| `Common`                                  | Shared telemetry, DTO and error contracts                           |
| `wasmtime`, `wasmtime-wasi`, `wasmparser` | `WASM` runtime, WASI support and module parsing (`wasm` feature)    |
| `tonic`                                   | `gRPC` transport (`grpc` feature)                                   |
| `Mist`                                    | WebSocket JSON-RPC transport (`websocket` feature)                  |
| `tokio`                                   | Async runtime                                                       |
| `serde`, `serde_json`                     | Manifest, configuration and message serialization                   |
| `clap`                                    | CLI parsing for the standalone binary                               |
| `bbtree`                                  | Ordered maps for host and extension state                           |
| `tracing`                                 | Structured logging                                                  |
| `Lexeme`, `Composite`, `Console`          | Workspace substrates for lexemes, assembly, composition and logging |
| `anyhow`, `thiserror`                     | Error handling                                                      |
| `reqwest`                                 | HTTP client (`wasm` feature)                                        |

---

## Security 🔒

Grove enforces security at multiple layers:

| Layer              | Mechanism                                                                                                                             |
| ------------------ | ------------------------------------------------------------------------------------------------------------------------------------- |
| **Crate level**    | `#![deny(unsafe_code)]`, `#![warn(missing_docs)]` and `#![warn(clippy::all)]` - no unsafe code permitted                              |
| **Runtime**        | `WASMtime` capability-based isolation - each extension runs in an independent sandbox                                                 |
| **Memory**         | Configurable per-extension memory limits via `WASM::Engine::MemoryManager` (default 512 MB)                                           |
| **Resources**      | `enable_fuel_metering` (default true) plus the epoch ticker enforcing `max_execution_time_ms` (default 30 s)                          |
| **Host functions** | Explicit registration through `WASM::Bridge::FunctionExport::HostFunctionRegistry` and typed `HostBridge` signatures                   |
| **Protocol auth**  | `MistTransport` reads `MountainWebSocketSecret` for shared-secret WebSocket auth; `ProtocolConfig` supports TLS and compression flags |
| **Type safety**    | Full `Rust` type system across the host-WASM boundary                                                                                 |

---

## Compatibility 🔌

Grove is designed to be compatible with:

| Target          | Integration                                                                                            |
| --------------- | ------------------------------------------------------------------------------------------------------ |
| **Cocoon** 🦋   | Shares the `VS Code` API surface, activation semantics and manifest parsing                            |
| **VS Code**     | Implements `vscode.d.ts` type definitions; supported API versions `1.80.0`-`1.90.0` (current `1.85.0`) |
| **Mountain** ⛰️ | Integrates via the `GroveService` gRPC protocol defined in `Proto/Grove.proto`, `IPC`, or `Mist`       |
| **Common** 🧩   | Uses shared telemetry, DTO and error contracts                                                         |
| **Mist** 🌫️     | Connects via `MistTransport` for event-driven pub/sub workflows (`websocket` feature)                  |
| **Platforms**   | `macOS`, `Linux` and `Windows` (Unix socket vs named pipe IPC)                                         |

---

## API Reference 📖

- [Architecture](https://github.com/CodeEditorLand/Grove/tree/Current/Documentation/GitHub/Architecture.md) -
  transport strategies, `WASM` runtime and feature gates
- [Deep Dive](https://github.com/CodeEditorLand/Grove/tree/Current/Documentation/GitHub/DeepDive.md) -
  extension lifecycle, activation and API bridge details
- **[Rust API Documentation](https://rust.documentation.grove.editor.land/)** 📖
- [Library Root](https://github.com/CodeEditorLand/Grove/tree/Current/Configuration/Source/Library.rs) -
  module index and crate attributes
- [Main](https://github.com/CodeEditorLand/Grove/tree/Current/Configuration/Source/Main.rs) -
  standalone binary and CLI modes
- [Host](https://github.com/CodeEditorLand/Grove/tree/Current/Configuration/Source/Host/ExtensionHost.rs) -
  extension host controller
- [WASM Runtime](https://github.com/CodeEditorLand/Grove/tree/Current/Configuration/Source/WASM/Runtime.rs) -
  `WASMtime` engine, store and limits
- [Transport](https://github.com/CodeEditorLand/Grove/tree/Current/Configuration/Source/Transport/Strategy.rs) -
  `TransportStrategy` and transport enum
- [Protocol](https://github.com/CodeEditorLand/Grove/tree/Current/Configuration/Source/Protocol.rs) -
  `SpineConnection` and `ProtocolConfig`
- [Assembly](https://github.com/CodeEditorLand/Grove/tree/Current/Configuration/Source/Assembly.rs) -
  `Composite::Element_Assembly!` declaration

---

## Related Documentation 📖

- [Land Documentation](https://github.com/CodeEditorLand/Land/tree/Current/Documentation/GitHub/README.md) -
  complete documentation index
- [CHANGELOG](https://github.com/CodeEditorLand/Grove/tree/Current/CHANGELOG.md) -
  version history
- [Architecture Overview](https://Editor.Land/Doc/architecture) - Land 🏞️ system
  architecture
- [Why WebAssembly](https://Editor.Land/Doc/why-wasm) - Why `WASM` for extension
  sandboxing
- **Mountain** ⛰️ - native desktop shell and backend -
  [GitHub](https://github.com/CodeEditorLand/Mountain)
- **Cocoon** 🦋 - `Node.js` extension-host sidecar -
  [GitHub](https://github.com/CodeEditorLand/Cocoon)
- **Common** 🧩 - shared abstract foundation and telemetry -
  [GitHub](https://github.com/CodeEditorLand/Common)
- **Mist** 🌫️ - pub/sub message bus for event-driven workflows -
  [GitHub](https://github.com/CodeEditorLand/Mist)

---

## License ⚖️

This project is released into the public domain under the **Creative Commons CC0
Universal** license. You are free to use, modify, distribute, and build upon
this work for any purpose, without any restrictions. For the full legal text,
see the
[`LICENSE`](https://github.com/CodeEditorLand/Grove/tree/Current/LICENSE) file.

---

## Changelog 📜

Stay updated with our progress! See
[`CHANGELOG.md`](https://github.com/CodeEditorLand/Grove/tree/Current/CHANGELOG.md)
for a history of changes.

---

## Funding & Acknowledgements 🙏🏻

**Land** 🏞️ is proud to be an open-source endeavor. Our journey is significantly
supported by the organizations and projects that believe in the future of
open-source software.

This project is funded through
[NGI0 Commons Fund](https://NLnet.NL/commonsfund), a fund established by
[NLnet](https://NLnet.NL) with financial support from the European Commission's
[Next Generation Internet](https://ngi.eu) program. Learn more at the
[NLnet project page](https://NLnet.NL/project/Land).

<table>
	<thead>
		<tr>
			<th align="left">
				<strong>
					Land
				</strong>
			</th>
			<th align="left">
				<strong>
					PlayForm
				</strong>
			</th>
			<th align="left">
				<strong>
					NLnet
				</strong>
			</th>
			<th align="left">
				<strong>
					NGI0 Commons Fund
				</strong>
			</th>
		</tr>
	</thead>
	<tbody>
		<tr>
			<td align="left" valign="middle">
				<a href="https://editor.land">
					<img width="60" src="https://raw.githubusercontent.com/CodeEditorLand/Asset/refs/heads/Current/Logo/Land.svg" alt="Land" />
				</a>
			</td>
			<td align="left" valign="middle">
				<a href="https://PlayForm.Cloud">
					<img width="76" src="https://raw.githubusercontent.com/PlayForm/Asset/refs/heads/Current/Logo/PlayForm.svg" alt="PlayForm" />
				</a>
			</td>
			<td align="left" valign="middle">
				<a href="https://NLnet.NL">
					<img width="240" src="https://NLnet.NL/logo/banner.svg" alt="NLnet" />
				</a>
			</td>
			<td align="left" valign="middle">
				<a href="https://NLnet.NL/commonsfund">
					<img width="240" src="https://NLnet.NL/image/logos/NGI0CommonsFund_tag_black_mono.svg" alt="NGI0 Commons Fund" />
				</a>
			</td>
		</tr>
	</tbody>
</table>

---

**Project Maintainers**: Source Open
([Source/Open@editor.land](mailto:Source/Open@editor.land)) |
[GitHub Repository](https://github.com/CodeEditorLand/Grove) |
[Report an Issue](https://github.com/CodeEditorLand/Grove/issues) |
[Security Policy](https://github.com/CodeEditorLand/Grove/security/policy)
