<table>
	<tr>
		<td>
			<a href="https://github.com/CodeEditorLand/Grove" target="_blank">
				<picture>
					<source media="(prefers-color-scheme: dark)" srcset="https://img.shields.io/github/last-commit/CodeEditorLand/Grove?label=Update&color=black&labelColor=black&logoColor=white&logoWidth=0" />
					<source media="(prefers-color-scheme: light)" srcset="https://img.shields.io/github/last-commit/CodeEditorLand/Grove?label=Update&color=white&labelColor=white&logoColor=black&logoWidth=0" />
					<img src="https://img.shields.io/github/last-commit/CodeEditorLand/Grove?label=Update&color=black&labelColor=black&logoColor=white&logoWidth=0" alt="Update" title="Update" />
				</picture>
			</a>
			<br />
			<a href="https://github.com/CodeEditorLand/Grove" target="_blank">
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
			<a href="https://github.com/CodeEditorLand/Grove" target="_blank">
				<picture>
					<source media="(prefers-color-scheme: dark)" srcset="https://img.shields.io/github/downloads/CodeEditorLand/Grove/total?label=Download&color=black&labelColor=black&logoColor=white&logoWidth=0" />
					<source media="(prefers-color-scheme: light)" srcset="https://img.shields.io/github/downloads/CodeEditorLand/Grove/total?label=Download&color=white&labelColor=white&logoColor=black&logoWidth=0" />
					<img src="https://img.shields.io/github/downloads/CodeEditorLand/Grove/total?label=Download&color=black&labelColor=black&logoColor=white&logoWidth=0" alt="Download" title="Download" />
				</picture>
			</a>
		</td>
	</tr>
</table>

# [**Grove**][Grove] 🌳

**Plane / Owner** - Product plane, owner [`Grove`][Grove] 🌳: consumes
observed/classified `RouteState` rows and generated contracts; never reads
`Research/Keys`, driver crates or `Research/` artifacts; boundary audited by
`Boundary` (`MaintainBoundary` / `ElementBoundary` gates).

The Native `Rust`/`WebAssembly` Extension Host for Land 🏞️

[**Grove**][Grove] 🌳 is the native `Rust`/`WebAssembly` extension host for the
[**Land**][Land] 🏞️ Code Editor. It provides the `extension-host` capability: a
`Wasmtime` sandbox that runs `WASM`-compiled `VS Code` extensions and presents
the same `VS Code` API surface as [**Cocoon**][Cocoon] 🦋. [`Grove`][Grove] 🌳
is not a store and does not replace [`Cocoon`][Cocoon] 🦋's `Node.js` host for
npm extensions.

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

## Table of Contents 📑

1. [Overview](#overview)
2. [Key Features](#key-features)
3. [Core Architecture Principles](#core-architecture-principles)
4. [System Architecture](#system-architecture)
5. [Key Components](#key-components)
6. [Project Structure](#project-structure)
7. [In the Land Project](#in-the-land-project)
8. [Getting Started](#getting-started)
9. [Security](#security)
10. [Compatibility](#compatibility)
11. [API Reference](#api-reference)
12. [Related Documentation](#related-documentation)
13. [License](#license)
14. [Changelog](#changelog)
15. [Funding & Acknowledgements](#funding--acknowledgements)

---

## Overview 📋

[**Grove**][Grove] 🌳 is the native `Rust`/`WebAssembly` extension host for the
[**Land**][Land] 🏞️ Code Editor. It provides the `extension-host` capability: a
`Wasmtime` sandbox that runs `WASM`-compiled `VS Code` extensions and shares the
`VS Code` API surface with [**Cocoon**][Cocoon] 🦋. [`Grove`][Grove] 🌳 is not a
store and does not replace [`Cocoon`][Cocoon] 🦋's `Node.js` host for npm
extensions. It supports `gRPC`, `IPC`, direct `WASM` and [`Mist`][Mist] 🌫️
`WebSocket` transports. It implements the `VS Code` API surface for versions
1.80.0 to 1.90.0, currently 1.85.0.

[`Cocoon`][Cocoon] 🦋 is the `Node.js` host for npm-based extensions;
[`Grove`][Grove] 🌳 is the separate `Rust`/`WASM` host. The two share the
`VS Code` API surface and activation semantics, so extensions can move between
them. Non-`WASM` extensions (`Native`, `JavaScript` and `Unknown`) are
classified by [`Grove`][Grove] 🌳 and deferred to the
[`Cocoon`][Cocoon] 🦋/`Node` host rather than activated by [`Grove`][Grove] 🌳
itself.

For [**Land**][Land] 🏞️ users, [`Grove`][Grove] 🌳 adds a native path for
extensions that need more than the `Node.js` host provides. Each extension runs
in a `Wasmtime` sandbox with memory and time limits. It can only use the
capabilities it is granted.

`VS Code` extensions run with full `Node.js` capabilities in a shared process. A
malicious or buggy extension can access any file, make any network request, and
read another extension's state. [`Grove`][Grove] 🌳 enforces sandboxing in the
`Wasmtime` runtime: an extension can only touch what you explicitly grant.

**[`Grove`][Grove] 🌳 is engineered to:**

1. **Provide Native Extension Hosting** - Execute `WASM`-compiled `VS Code`
   extensions through the `Wasmtime` engine and the `ExtensionHost` lifecycle.
2. **Enable Secure Sandboxing** - Isolate untrusted extensions using `Wasmtime`
   with configurable memory limits, execution deadlines and explicit host
   functions.
3. **Support Multiple Transports** - Communicate with [`Mountain`][Mountain] ⛰️
   via `gRPC`, `IPC`, `WASM` host functions, or the [`Mist`][Mist] 🌫️ WebSocket
   transport.
4. **Maintaining [`Cocoon`][Cocoon] 🦋 Compatibility** - Share the same
   `VS Code` API surface and activation semantics so extensions can move between
   the `Node.js` and native hosting environments.

---

## Key Features 🔐

- **`WASM` Runtime Integration.**

    Extensions run in a `Wasmtime` sandbox with a default 512 MB memory limit
    and 30 s execution deadline. Host functions are registered explicitly.
    `WASMConfig` exposes memory limit, max execution time, WASI, debug, threads,
    host-memory, fuel, lazy-compilation, cache and optimization flags;
    `MemoryLimits` defaults to 512 MB max / 64 MB initial, table size 1024, 10
    memories, 10 tables and 100 instances, and the runtime ticks epochs every
    100 ms (falling back to fuel-only without a tokio runtime). WASI preview1
    grants are denied by default and added explicitly through `GrantWasiDir`,
    `GrantWasiEnv`, `GrantWasiArg`, `InheritWasiEnv`, `InheritWasiArgs`,
    `InheritWasiStdio` and `AllowWasiNetwork`.

- **Multiple Transport Strategies.**

    [`Grove`][Grove] 🌳 can reach [**Mountain**][Mountain] ⛰️ over `gRPC`,
    `IPC`, direct `WASM` calls, or the [**Mist**][Mist] 🌫️ `WebSocket` transport
    behind the `websocket` feature. `gRPC` and `WASM` are Cargo features; `IPC`
    is always compiled. `Transport::default` builds a gRPC transport at
    `127.0.0.1:50050` (falling back to `0.0.0.0:50050`) when `grpc` is enabled,
    otherwise the platform IPC transport.

- **Standalone Binary and Verbs.**

    The [`Grove`][Grove] 🌳 binary exposes five verbs: `Standalone`, `Service`,
    `Validate`, `Build` and `List`. `Standalone` can load and activate one
    extension with its own limits, or stay running until Ctrl+C. `Service`
    registers with [`Mountain`][Mountain] ⛰️ and keeps running. `Validate`
    validates one manifest, `Build` validates and copies a pre-built `.wasm`
    module, and `List` reports discovered extensions as inactive. Every verb
    accepts `--Verbose` (`-v`, repeatable) and `--LogFormat plain|json`.

- **Cross-Platform.**

    Runs on `macOS`, `Linux` and `Windows`. Local `IPC` uses a Unix socket on
    Unix and a named pipe on `Windows`.

- **`VS Code` API Compatibility.**

    Implements the `VS Code` extension API facade for versions 1.80.0 through
    1.90.0, currently 1.85.0. `API::VSCode` is split into `CommandSurface`,
    `Contract`, `ExtensionSurface`, `LanguageSurface`, `WindowSurface` and
    `WorkspaceSurface`; `APIBridgeImpl` registers built-ins across `env`,
    `commands`, `extensions`, `workspace`, `window`, `languages`, `tasks`,
    `debug`, `scm`, `comments`, `notebooks`, `lm`, `authentication`, `tests`,
    `chat` and `l10n`. `workspace.fs.*` round-trips to the real
    [`Mountain`][Mountain] ⛰️ `file:*` handlers (`file:read`, `file:write`,
    `file:stat`, `file:readdir`, `file:mkdir`, `file:delete`, `file:rename`,
    `file:copy`); `workspace.encode`/`decode` use local codecs for UTF-8,
    UTF-16LE/BE, base64, hex, ASCII and Latin-1. Create and register built-ins
    return handle objects retained in the bridge; `api.dispose` or extension
    deactivation releases them. Per-object handles cover
    `window.outputChannel.*`, `window.terminal.*`, `window.webviewPanel.*`,
    `window.treeView.*`, `window.quickPick.*`, `window.inputBox.*`,
    `window.statusBarItem.*` and `languages.diagnosticCollection.*`; telemetry
    logger handles expose `logUsage`, `logError` and `entries`. Event
    subscriptions fan out through `EventDispatcher`, provider callbacks reach
    the registering guest through `on_request`, and command registrations route
    to the owning guest. `l10n.t` substitutes positional `{n}` placeholders;
    `l10n.bundle` loads a JSON bundle from `VSCODE_L10N_BUNDLE` or a `file://`
    `VSCODE_L10N_URI` and falls back to a synthesized bundle; `l10n.uri` reads
    `VSCODE_L10N_URI`. `window.state` and `window.activeColorTheme` read
    `nativeHost:*` and `themes:getActive`.

- **Secure by Default.**

    Unsafe code is denied at the crate root. Each extension runs in a `Wasmtime`
    sandbox with explicit host functions and configurable limits.

- **`Spine` Protocol.**

    [`Grove`][Grove] 🌳 models the `Spine` connection to
    [**Mountain**][Mountain] ⛰️ with connection state, heartbeats and metrics
    through `Protocol::SpineConnection` and `ProtocolConfig`. `ProtocolConfig`
    carries the protocol version `1.0.0` and the Mountain endpoint
    `ws://127.0.0.1:5051` (the generated DebugREPL row Mountain's Mist
    WebSocket serves on); heartbeat timing (30 s interval, 3 missed beats) is
    `SpineConnection::HeartbeatConfig`, and connect/request timeouts and
    keepalive are `TransportConfig`. The protocol layer models the connection;
    the `gRPC` transport is the wire path.

- **Development Logging and Telemetry.**

    Telemetry is OTLP-only and opt-in for development. `DevLog` writes
    `Trace`-filtered `dev_log!` lines and debug-only spans with Unix-epoch
    nanosecond timestamps; `Trace=all` and `Trace=short` enable every tag.
    `Main.rs` initializes shared telemetry at boot with tier
    [`Grove`][Grove] 🌳. `.env.Land.Telemetry` sets `Emit=false`,
    `Capture=false`, `Trace=` (empty) and `Record=0`; code fallback defaults are
    `Emit=true`, `Capture=true` and `Trace=all`; `Record` gates
    [`Mountain`][Mountain] ⛰️'s dev-log file sink, not an OTLP payload mirror.
    `--Verbose`/`-v` and `--LogFormat` install a `tracing` subscriber with plain
    or JSON output.

- **Element Assembly.**

    [`Grove`][Grove] 🌳's Element assembly declares `Module`, `WASMRuntime`,
    `ExtensionHost`, `Transport` and `Policy` materials. It requires a socket
    and provides the `extension-host` capability.

---

## Core Architecture Principles 🏗️

| Principle                 | Description                                                                                                                             | Key Components                                                                                                                                                                              |
| ------------------------- | --------------------------------------------------------------------------------------------------------------------------------------- | ------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------- |
| **Security First**        | Isolate extensions in `WASMtime` with configurable memory and execution limits; unsafe code is denied at the crate level.               | `WASM::Engine::Runtime`, `WASM::Engine::MemoryManager`, `WASM::Bridge::HostBridge`, `WASM::Bridge::FunctionExport`                                                                          |
| **Transport Agnosticism** | Multiple communication strategies behind one `TransportStrategy` trait so deployment choice is a configuration flag, not a code change. | `Transport::Strategy::TransportStrategy`, `Transport::Channel::gRPCTransport`, `Transport::Channel::IPCTransport`, `Transport::Channel::WASMTransport`, `Transport::Channel::MistTransport` |
| **API Surface Parity**    | Implement the `VS Code` extension API (`vscode.d.ts`) so extensions port between [`Cocoon`][Cocoon] 🦋 and [`Grove`][Grove] 🌳.         | `API::VSCode`, `API::Types`, `Host::Runtime::APIBridge::APIBridgeImpl`, `Host::Runtime::Activation::Engine::ActivationEngine`                                                               |
| **Composability**         | Modular separation of host core, `WASM` runtime, transport layer and protocol handling; each module compiles and tests independently.   | `Host::*`, `WASM::*`, `Transport::*`, `Protocol::*`, `API::*`                                                                                                                               |
| **Feature-Gated Edges**   | `gRPC`, `WASM` and [`Mist`][Mist] 🌫️ are Cargo features so a standalone or minimal build does not pull unused runtimes.                 | `Cargo.toml`, `Transport::Channel::MistTransport`, `WASM::*`, `DevLog`                                                                                                                      |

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
        subgraph BIN["CLI/ + Binary/"]
            Entry["Main::Entry + CLI::Root 🚀"]:::grove
            Verbs["CLI::Verb + CLI::Run 📟"]:::grove
            RuntimeBuild["Binary::Build::RuntimeBuild 🏗️"]:::grove
            ServiceReg["Binary::Build::ServiceRegister"]:::grove
        end
        subgraph HOST["Host/ - Extension Lifecycle"]
            ExtHost["Extension/ExtensionHost.rs 🏡 controller"]:::grove
            ExtMgr["Extension/ExtensionManager.rs 🔍 discovery"]:::grove
            Activation["Runtime/Activation/ ⚡ events + engine"]:::grove
            Lifecycle["Runtime/Lifecycle/ 🔄 state machine"]:::grove
            APIBridge["Runtime/APIBridge/APIBridgeImpl.rs 🌉 API call bridge"]:::grove
            HostCfg["Configuration/Config.rs + Concurrency.rs"]:::grove
            ExtHost --> ExtMgr --> Activation --> Lifecycle
            Activation --> APIBridge
            HostCfg --> ExtHost
        end
        subgraph API["API/ - VS Code API Surface"]
            VSCode["VSCode.rs 📋 facade categories"]:::grove
            Types["Types/ 🧱 value types"]:::grove
            APIBridge --> VSCode --> Types
        end
        subgraph WASM_RT["WASM/ - WASMtime Runtime"]
            WASMRuntime["Engine/Runtime.rs 🚀 engine + store + epoch"]:::wasm
            ModLoader["Engine/ModuleLoader.rs 📦 compile + instantiate"]:::wasm
            MemMgr["Engine/MemoryManager.rs 📏 limits + tracking"]:::wasm
            HostBridge["Bridge/HostBridge.rs 🔗 host↔guest calls"]:::wasm
            FuncExport["Bridge/FunctionExport.rs 🧩 host registry"]:::wasm
            EventDisp["Bridge/EventDispatcher.rs 📨 guest events"]:::wasm
            WASMRuntime --> ModLoader
            ModLoader --> MemMgr
            WASMRuntime --> HostBridge
            HostBridge --> FuncExport
            HostBridge --> EventDisp
        end
        subgraph TRANSPORT["Transport/ - Strategy Pattern"]
            Strategy["Strategy/Transport.rs - TransportStrategy + Enum"]:::transport
            gRPC["Channel/gRPCTransport.rs"]:::transport
            IPC["Channel/IPCTransport.rs"]:::transport
            WASMTrans["Channel/WASMTransport.rs"]:::transport
            MistTrans["Channel/MistTransport.rs 💬 websocket feature"]:::transport
            Strategy --- gRPC
            Strategy --- IPC
            Strategy --- WASMTrans
            Strategy --- MistTrans
        end
        subgraph PROTO["Protocol/"]
            Spine["SpineConnection.rs 🦴 connection + ProtocolConfig"]:::grove
        end
        subgraph SUPPORT["Services + Common + DevLog"]
            ConfigSvc["Services/ConfigurationService.rs"]:::grove
            DevLog["DevLog.rs 📝 Trace tags + OTLP spans"]:::grove
        end

        Verbs --> Entry --> RuntimeBuild --> ExtHost
        ExtHost --> WASMRuntime
        ExtHost --> APIBridge
        ExtHost --> Strategy
        ServiceReg --> Spine
        ExtHost -. uses .-> ConfigSvc
        Entry -. logs .-> DevLog
    end

    subgraph MOUNTAIN["Mountain ⛰️"]
        Endpoint["GroveService gRPC / Spine endpoint 🌿"]:::mountain
    end

    subgraph COCOON["Cocoon 🦋 sibling Node.js host"]
        CocoonRef["Node.js extension host, same VS Code API surface"]:::cocoon
    end

    gRPC -->|"Grove.GroveService/ExtensionAPICall"| Endpoint
    IPC -->|"Unix socket / named pipe"| Endpoint
    MistTrans -.->|"WebSocket JSON-RPC"| Endpoint
    APIBridge -.->|"shares API surface"| CocoonRef
```

**Connection paths:**

| Path                                                                  | Protocol / Mechanism                                                                                                                                                                           | Use Case                                                 |
| --------------------------------------------------------------------- | ---------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------- | -------------------------------------------------------- |
| [`Grove`][Grove] 🌳 → [`Mountain`][Mountain] ⛰️ via `gRPC`            | `tonic` HTTP/2 `Grove.GroveService/ExtensionAPICall`; `Standalone --gRPCAddress` defaults to `127.0.0.1:50051`; `Transport::default()` builds gRPC at `127.0.0.1:50050` when `grpc` is enabled | Distributed deployment, remote extensions                |
| [`Grove`][Grove] 🌳 → [`Mountain`][Mountain] ⛰️ via `IPC`             | Unix domain socket `grove-ipc.sock` or `Windows` named pipe `\\.\pipe\grove-ipc`; 4-byte big-endian length + JSON `TransportMessage`; 64 MiB frame cap                                         | Local single-machine communication                       |
| [`Grove`][Grove] 🌳 → [`Mountain`][Mountain] ⛰️ via [`Mist`][Mist] 🌫️ | JSON-RPC over [`Mist`][Mist] WebSocket (`websocket` feature); shared secret from `MountainWebSocketSecret`; reconnect backoff                                                                  | Event-driven, decoupled workflows                        |
| [`Grove`][Grove] 🌳 → [`Cocoon`][Cocoon] 🦋                           | Shared `VS Code` API surface                                                                                                                                                                   | Extension portability between native and `Node.js` hosts |
| Extension → `WASMtime`                                                | `WASM` host functions via `HostBridge` / `FunctionExport`; guest events via `EventDispatcher`                                                                                                  | Sandboxed extension execution                            |
| `APIBridge` → `API::VSCode`                                           | Direct call                                                                                                                                                                                    | Typed `VS Code` API wrappers                             |
| `DevLog` → `Console::Telemetry`                                       | Debug-only `OTLP` span export, dev opt-in                                                                                                                                                      | Local trace visibility                                   |
| `Binary` → `RuntimeBuild`                                             | Library call with `WASMConfig` limits                                                                                                                                                          | Host construction for standalone and service modes       |

---

## Key Components 🧩

| Component                   | Path                                                           | Description                                                                                                                                                                                                                                                                                                                                                                                                                                                                                                    |
| --------------------------- | -------------------------------------------------------------- | -------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------- |
| Library Root                | `Configuration/Source/Library.rs`                              | Crate root (`LibraryGrove`, `cdylib` + `rlib`), module index and crate attributes.                                                                                                                                                                                                                                                                                                                                                                                                                             |
| Binary Entry                | `Configuration/Source/Main.rs`                                 | Binary entry; initializes shared telemetry, parses the verb and dispatches.                                                                                                                                                                                                                                                                                                                                                                                                                                    |
| CLI Root                    | `Configuration/Source/CLI/Root.rs`                             | `clap` root parser named [`Grove`][Grove] 🌳 with one optional verb.                                                                                                                                                                                                                                                                                                                                                                                                                                           |
| CLI Verbs                   | `Configuration/Source/CLI/Verb.rs`                             | Closed five-verb enum (`Standalone`, `Service`, `Validate`, `Build`, `List`); every verb carries `--Verbose` and `--LogFormat`.                                                                                                                                                                                                                                                                                                                                                                                |
| CLI Dispatch                | `Configuration/Source/CLI/Run/Fn.rs`                           | Exhaustive verb dispatch.                                                                                                                                                                                                                                                                                                                                                                                                                                                                                      |
| CLI Modes                   | `Configuration/Source/CLI/Run/Modes/`                          | `RunStandalone`, `RunService`, `RunValidation`, `RunBuild`, `RunList` and `KeepRunning`.                                                                                                                                                                                                                                                                                                                                                                                                                       |
| Assembly                    | `Configuration/Source/Assembly.rs`                             | `Composite::Element_Assembly!` declaration (materials, requires, provides).                                                                                                                                                                                                                                                                                                                                                                                                                                    |
| Boundary                    | `Configuration/Source/Boundary.rs`                             | Product-plane boundary gate delegated to `Common::Boundary`.                                                                                                                                                                                                                                                                                                                                                                                                                                                   |
| Metadata                    | `Configuration/Source/Metadata.rs`                             | Version and build metadata (`CARGO_PKG_VERSION`, `VERGEN_BUILD_TIMESTAMP`).                                                                                                                                                                                                                                                                                                                                                                                                                                    |
| Template Lexeme             | `Configuration/Source/Template.rs`                             | Local `G!` lexeme declaration (`L! { local G }`).                                                                                                                                                                                                                                                                                                                                                                                                                                                              |
| DevLog                      | `Configuration/Source/DevLog.rs`                               | `dev_log!`, `otel_span!`, `NowNano` and `EmitOTLPSpan` through `Console::Telemetry`.                                                                                                                                                                                                                                                                                                                                                                                                                           |
| Build Script                | `Configuration/Build.rs`                                       | `vergen` metadata, proto compilation for non-WASM targets with `grpc`, and WASM build flags.                                                                                                                                                                                                                                                                                                                                                                                                                   |
| ExtensionHost               | `Configuration/Source/Host/Extension/ExtensionHost.rs`         | Main controller: extension manager, activation engine, API bridge, WASM runtime and transport.                                                                                                                                                                                                                                                                                                                                                                                                                 |
| ExtensionManager            | `Configuration/Source/Host/Extension/ExtensionManager.rs`      | Extension discovery, manifest parsing, state and statistics.                                                                                                                                                                                                                                                                                                                                                                                                                                                   |
| Activation                  | `Configuration/Source/Host/Runtime/Activation/`                | Activation engine, events, handlers, context, records, reports, errors, results and `WildMatch`.                                                                                                                                                                                                                                                                                                                                                                                                               |
| Lifecycle                   | `Configuration/Source/Host/Runtime/Lifecycle/`                 | Lifecycle manager, state, events, event handler and event record.                                                                                                                                                                                                                                                                                                                                                                                                                                              |
| APIBridge                   | `Configuration/Source/Host/Runtime/APIBridge/APIBridgeImpl.rs` | Built-in API methods, handles, subscriptions, command and provider routing.                                                                                                                                                                                                                                                                                                                                                                                                                                    |
| Host Config                 | `Configuration/Source/Host/Configuration/Config.rs`            | `HostConfig` (extension capacity, lazy activation, hot reload, discovery paths, API logging) and activation concurrency clamping.                                                                                                                                                                                                                                                                                                                                                                              |
| Concurrency                 | `Configuration/Source/Host/Configuration/Concurrency.rs`       | Concurrency ceiling (`MaxConcurrentActivations`) for guest activation.                                                                                                                                                                                                                                                                                                                                                                                                                                         |
| VSCode API                  | `Configuration/Source/API/VSCode.rs`                           | VS Code API facade categories (`CommandSurface`, `Contract`, `ExtensionSurface`, `LanguageSurface`, `WindowSurface`, `WorkspaceSurface`).                                                                                                                                                                                                                                                                                                                                                                      |
| API Types                   | `Configuration/Source/API/Types/`                              | Shared API value types (`CompletionItem`, `Diagnostic`, `Location`, `Position`, `Range`, `TextEdit`, `WorkspaceEdit`, ...).                                                                                                                                                                                                                                                                                                                                                                                    |
| API Utils                   | `Configuration/Source/API/Utils/`                              | JSON value conversion helpers.                                                                                                                                                                                                                                                                                                                                                                                                                                                                                 |
| API Version Gate            | `Configuration/Source/API.rs`                                  | Supported API range (`1.80.0`-`1.90.0`, current `1.85.0`) and `IsAPIVersionSupported`.                                                                                                                                                                                                                                                                                                                                                                                                                         |
| WASM Runtime                | `Configuration/Source/WASM/Engine/Runtime.rs`                  | `WASMtime` engine and store, epoch ticker, fuel metering configuration and execution deadline.                                                                                                                                                                                                                                                                                                                                                                                                                 |
| ModuleLoader                | `Configuration/Source/WASM/Engine/ModuleLoader.rs`             | `WASM` module loading, compilation, caching and instantiation.                                                                                                                                                                                                                                                                                                                                                                                                                                                 |
| MemoryManager               | `Configuration/Source/WASM/Engine/MemoryManager.rs`            | Configurable memory limits, allocation accounting and statistics.                                                                                                                                                                                                                                                                                                                                                                                                                                              |
| HostBridge                  | `Configuration/Source/WASM/Bridge/HostBridge.rs`               | Host function registry, async callbacks, typed signatures and value codecs.                                                                                                                                                                                                                                                                                                                                                                                                                                    |
| FunctionExport              | `Configuration/Source/WASM/Bridge/FunctionExport.rs`           | `HostFunctionRegistry` and `_host` linker exports for registered host functions.                                                                                                                                                                                                                                                                                                                                                                                                                               |
| EventDispatcher             | `Configuration/Source/WASM/Bridge/EventDispatcher.rs`          | Guest `on_event` and `on_request` dispatch.                                                                                                                                                                                                                                                                                                                                                                                                                                                                    |
| GuestMemory                 | `Configuration/Source/WASM/Bridge/GuestMemory.rs`              | Guest allocator and memory reads/writes.                                                                                                                                                                                                                                                                                                                                                                                                                                                                       |
| Transport Strategy          | `Configuration/Source/Transport/Strategy/Transport.rs`         | Transport union (`gRPC`, `IPC`, `WASM`, `WebSocket`) and default selection.                                                                                                                                                                                                                                                                                                                                                                                                                                    |
| Transport Strategy Trait    | `Configuration/Source/Transport/Strategy/TransportStrategy.rs` | `TransportStrategy` trait.                                                                                                                                                                                                                                                                                                                                                                                                                                                                                     |
| gRPC Transport              | `Configuration/Source/Transport/Channel/gRPCTransport.rs`      | Lazily connected `tonic` channel; `Grove.GroveService/ExtensionAPICall`.                                                                                                                                                                                                                                                                                                                                                                                                                                       |
| IPC Transport               | `Configuration/Source/Transport/Channel/IPCTransport.rs`       | Unix domain socket or `Windows` named pipe transport.                                                                                                                                                                                                                                                                                                                                                                                                                                                          |
| WASM Transport              | `Configuration/Source/Transport/Channel/WASMTransport.rs`      | Direct module calls through the `WASM` runtime.                                                                                                                                                                                                                                                                                                                                                                                                                                                                |
| [`Mist`][Mist] 🌫️ Transport | `Configuration/Source/Transport/Channel/MistTransport.rs`      | JSON-RPC over [`Mist`][Mist] WebSocket (`websocket` feature) with shared-secret auth and reconnect backoff.                                                                                                                                                                                                                                                                                                                                                                                                    |
| Transport Factory           | `Configuration/Source/Transport/Factory/`                      | `CreateDefaultTransport`, `CreategRPCTransport`, `CreateIPCTransport`, `CreateWASMTransport`, `CreateWebSocketTransport`.                                                                                                                                                                                                                                                                                                                                                                                      |
| Transport Config            | `Configuration/Source/Transport/TransportConfig/`              | `TransportConfig` defaults and builders (timeouts, keepalive, retries).                                                                                                                                                                                                                                                                                                                                                                                                                                        |
| Protocol                    | `Configuration/Source/Protocol/SpineConnection.rs`             | `SpineConnection`, connection state, heartbeat config and metrics.                                                                                                                                                                                                                                                                                                                                                                                                                                             |
| Protocol Config             | `Configuration/Source/Protocol/ProtocolConfig.rs`              | Protocol version and Mountain endpoint fields.                                                                                                                                                                                                                                                                                                                                                                                                                                     |
| Protocol Constants          | `Configuration/Source/Protocol/Constants.rs`                   | Protocol defaults.                                                                                                                                                                                                                                                                                                                                                                                                                                                                                             |
| Configuration Service       | `Configuration/Source/Services/ConfigurationService.rs`        | Extension-level configuration service.                                                                                                                                                                                                                                                                                                                                                                                                                                                                         |
| Service Trait               | `Configuration/Source/Services/Service.rs`                     | `Service` trait (`name`, `start`, `stop`, `IsRunning`).                                                                                                                                                                                                                                                                                                                                                                                                                                                        |
| Service Config              | `Configuration/Source/Services/ServiceConfig.rs`               | Service enable flag and name record.                                                                                                                                                                                                                                                                                                                                                                                                                                                                           |
| Common Traits               | `Configuration/Source/Common/Traits.rs`                        | Extension context, metadata, configuration, lifecycle, serialization and observability traits.                                                                                                                                                                                                                                                                                                                                                                                                                 |
| Common Error                | `Configuration/Source/Common/Error.rs`                         | `GroveError` and `GroveResult` error types.                                                                                                                                                                                                                                                                                                                                                                                                                                                                    |
| Runtime Build               | `Configuration/Source/Binary/Build/RuntimeBuild.rs`            | Builds a host over a transport and live runtime with CLI limits.                                                                                                                                                                                                                                                                                                                                                                                                                                               |
| Service Register            | `Configuration/Source/Binary/Build/ServiceRegister.rs`         | `grove:*` service registration, heartbeat and query requests to [`Mountain`][Mountain] ⛰️.                                                                                                                                                                                                                                                                                                                                                                                                                     |
| CLI Args                    | `Configuration/Source/Binary/Main/CLIArgs.rs`                  | Standalone argument record and defaults.                                                                                                                                                                                                                                                                                                                                                                                                                                                                       |
| Entry                       | `Configuration/Source/Binary/Main/Entry.rs`                    | Mode dispatch and validation, build and list helpers. `BuildResultRow` (Kind `GroveBuildResult`, `NoticeID` = output path), `BinaryExtensionInfoRow` (Kind `GroveBinaryExtensionInfo`, `NoticeID` = name) and `ValidationResultRow` (Kind `GroveValidationResult`, `NoticeID` = valid/invalid) are the canonical Container row aliases. `RuntimeBuild` and `HeartbeatHandle` are classified mechanisms; `ServiceRegistration` and `ServiceRegistrationResult` are external serde wire DTOs preserved verbatim. |
| Element Card                | `Source/Template.rs`                                           | Index-card renderer for the Element (`🌳`).                                                                                                                                                                                                                                                                                                                                                                                                                                                                    |

---

## Project Structure 🗺️

```text
Element/Grove/
├── Configuration/
│   ├── Build.rs                       # Build script (vergen, proto, WASM flags)
│   ├── Build/                         # CompileProtos, ConfigureWASMBuild
│   └── Source/
│       ├── Library.rs                 # Crate root and module index
│       ├── Main.rs                    # Binary entry; telemetry, verb parse and dispatch
│       ├── Assembly.rs                # Five-material Element assembly declaration
│       ├── Boundary.rs                # Product-plane boundary gate
│       ├── Metadata.rs                # Version and build metadata
│       ├── Init.rs                    # Library initialization
│       ├── Version.rs                 # Version string
│       ├── Template.rs                # Local G! lexeme
│       ├── DevLog.rs                  # dev_log!/otel_span!, NowNano, EmitOTLPSpan
│       ├── CLI.rs
│       │   ├── Root.rs                # clap root parser named Grove
│       │   ├── Verb.rs                # Five-verb enum + Common flags
│       │   └── Run/                   # Fn dispatch, Modes/, Setup/
│       ├── Binary.rs
│       │   ├── Build/{RuntimeBuild,ServiceRegister}.rs
│       │   └── Main/{CLIArgs,Entry}.rs
│       ├── Common.rs
│       │   ├── Config.rs              # Shared default constants
│       │   ├── Error.rs               # GroveError / GroveResult
│       │   ├── Result.rs              # Common result alias
│       │   ├── Traits.rs              # Extension context, metadata, lifecycle traits
│       │   └── Utils.rs               # Timestamp, ID and sleep helpers
│       ├── Host.rs
│       │   ├── Extension/
│       │   │   ├── ExtensionHost.rs   # Controller
│       │   │   └── ExtensionManager.rs # Discovery and manifest parsing
│       │   ├── Runtime/
│       │   │   ├── Activation/        # ActivationEngine, events, reports
│       │   │   ├── Lifecycle/         # LifecycleManager, state, events
│       │   │   └── APIBridge/         # APIBridgeImpl and built-ins
│       │   └── Configuration/
│       │       ├── Config.rs          # HostConfig
│       │       └── Concurrency.rs     # MaxConcurrentActivations
│       ├── API.rs
│       │   ├── Types/                 # CompletionItem, Diagnostic, Position, Range, ...
│       │   ├── Utils/                 # JSON conversion helpers
│       │   └── VSCode.rs + VSCode/    # Facade categories
│       ├── WASM.rs
│       │   ├── Engine/{Runtime,ModuleLoader,MemoryManager}.rs
│       │   ├── Bridge/{HostBridge,FunctionExport,EventDispatcher,GuestMemory}.rs
│       │   ├── InitWASMRuntime.rs
│       │   └── Limit.rs + WASMStats/
│       ├── Transport.rs
│       │   └── Transport/
│       │       ├── Strategy/          # Transport, TransportStrategy, TransportType, Request, TransportMessage
│       │       ├── Channel/           # gRPCTransport, IPCTransport, WASMTransport, MistTransport
│       │       ├── Factory/           # Create*Transport helpers
│       │       ├── TransportConfig/   # TransportConfig defaults and builders
│       │       └── Limit/             # Default connection and request timeouts
│       ├── Protocol.rs
│       │   ├── SpineConnection.rs     # Spine connection state and metrics
│       │   ├── ProtocolConfig.rs      # Protocol version and Mountain endpoint
│       │   ├── MessageType.rs
│       │   ├── Constants.rs
│       │   └── ProtocolError.rs
│       └── Services/
│           ├── ConfigurationService.rs
│           ├── Service.rs
│           └── ServiceConfig.rs
├── Proto/
│   └── Grove.proto                    # GroveService and GroveEventStream gRPC definitions
├── Documentation/
│   ├── GitHub/{README,Architecture,DeepDive}.md
│   └── Rust/                          # Cargo doc output
├── Source/
│   └── Template.rs                    # Element index card
├── Test/
│   ├── Assembly.rs                    # Element assembly declaration test
│   └── Boundary.rs                    # Product-plane boundary test
├── Cargo.toml
├── CHANGELOG.md
├── LICENSE
└── README.md
```

---

## In the Land Project 🔌

[`Grove`][Grove] 🌳 serves as the native `Rust`/`WASM` extension host alongside
[`Cocoon`][Cocoon] 🦋 (the `Node.js` host). Together they provide the two
execution environments for the Land 🏞️ editor's extension system:

| Host                    | Language                   | Runtime         | Sandboxing                |
| ----------------------- | -------------------------- | --------------- | ------------------------- |
| [**Grove**][Grove] 🌳   | `Rust`, `WASM`             | `WASMtime`      | Capability-based sandbox  |
| [**Cocoon**][Cocoon] 🦋 | `TypeScript`, `JavaScript` | `Node.js` child | Child-process supervision |

[`Grove`][Grove] 🌳 communicates with [`Mountain`][Mountain] ⛰️ via `gRPC`
(`Grove.GroveService/ExtensionAPICall`; `Standalone --gRPCAddress` default
`127.0.0.1:50051`, `Transport::default()` gRPC at `127.0.0.1:50050`, protocol
endpoint default `ws://127.0.0.1:5051`), `IPC` (Unix socket or `Windows` named
pipe), or the [`Mist`][Mist] 🌫️ WebSocket transport for event-driven workflows.
It shares the same `VS Code` API surface as [`Cocoon`][Cocoon] 🦋, enabling
extension porting between the `Node.js` and native hosting environments.

The `Transport::Strategy::Transport::StrategyTransport` abstracts all
communication strategies behind one interface, allowing deployment flexibility -
standalone process, distributed via `gRPC`, or integrated with
[`Mountain`][Mountain] ⛰️'s `Spine` protocol.

### Integration 🔗

| Consumer                    | How [`Grove`][Grove] 🌳 is Used                                                                                                                                                                                                         |
| --------------------------- | --------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------- |
| [**Mountain**][Mountain] ⛰️ | Connects via the `GroveService` gRPC protocol (`Proto/Grove.proto`), `IPC`, or [`Mist`][Mist] 🌫️; `Service --MountainAddress` default `127.0.0.1:50050`; `Transport::default()` gRPC at `127.0.0.1:50050`.                              |
| [**Common**][Common] 🧑🏻‍🏭     | Supplies shared telemetry (`Common::Telemetry`), DTO/error conventions and workspace vocabulary; [`Grove`][Grove] 🌳 initializes telemetry at boot.                                                                                     |
| [**Cocoon**][Cocoon] 🦋     | Sibling `Node.js` host sharing the `VS Code` API surface and activation semantics.                                                                                                                                                      |
| [**Mist**][Mist] 🌫️         | WebSocket JSON-RPC transport behind the `websocket` feature with shared-secret auth and reconnect backoff.                                                                                                                              |
| [**Vine**][Vine] 🌿         | Separate gRPC contract between [`Mountain`][Mountain] ⛰️ and [`Cocoon`][Cocoon] 🦋: loopback-only, token-authenticated and optionally TLS-wrapped; [`Grove`][Grove] 🌳's own gRPC transport uses `Grove.GroveService/ExtensionAPICall`. |
| [**Rest**][Rest] ⛱️         | Owns the compiled `VS Code` tree consumed by [`Cocoon`][Cocoon] 🦋 and [`Sky`][Sky] 🌌; [`Grove`][Grove] 🌳 implements its own `VS Code` API facade and does not read [`Rest`][Rest]'s compiled tree.                                   |
| **WASM extensions**         | Compiled extensions run in the `WASMtime` runtime through `ModuleLoader`, `MemoryManager`, `HostBridge` and `EventDispatcher`.                                                                                                          |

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

# Add the Mist WebSocket transport
cargo build --release --features websocket
```

From the Land repository root, `Maintain Build --Profile debug-grove` or
`Maintain Build --Profile production-grove` selects the [`Grove`][Grove] 🌳
route; `Maintain Build` accepts `--Variant <name>` for shell variants and
`--Profile <name>` for build profiles.

### Available Features ⚙️

| Feature     | Description                                                       |
| ----------- | ----------------------------------------------------------------- |
| `default`   | Enables `grpc` and `wasm`                                         |
| `grpc`      | `gRPC` transport support (`tonic` + `prost` + `tonic-prost`)      |
| `wasm`      | `WebAssembly` runtime support (`wasmtime` + `wasmtime-wasi`)      |
| `websocket` | [`Mist`][Mist] 🌫️ pub/sub `WebSocket` transport (`MistTransport`) |

### Test 🧪

```bash
# Unit tests and the Element assembly declaration test
cargo test -p Grove

# Assembly test only
cargo test -p Grove --test Assembly

# Boundary test only
cargo test -p Grove --test Boundary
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

# gRPC host server exposing GroveService and GroveEventStream
cargo run -p Grove -- Host --Transport wasm --ListenAddress 127.0.0.1:50051

# Validate an extension manifest
cargo run -p Grove -- Validate --ManifestPath /path/to/extension/package.json

# Validate and copy a pre-built WASM module
cargo run -p Grove -- Build --Source /path/to/module.wasm --Output module.wasm --OptLevel 3

# List discovered extensions
cargo run -p Grove -- List
```

Every verb also accepts `--Verbose` (`-v`, repeatable) and
`--LogFormat plain|json` (default `plain`). `Standalone --Transport` accepts
`grpc`, `ipc` or `wasm`; any other value is refused, and the parser default
`wcs` is refused too, so pass `--Transport grpc`, `ipc` or `wasm` explicitly.
`Build`'s `--OptLevel` and `--Target` are accepted but unused. `List` reports
discovery state only and marks every entry inactive. `Service` sends
`grove:registerService`; `--AutoReconnect` is accepted but the registration path
does not re-establish a dropped connection.

### As a Library 📦

```rust
use std::path::PathBuf;

use LibraryGrove::Host::Extension::ExtensionHost::ExtensionExtensionHost as ExtensionHost;
use LibraryGrove::Transport::Strategy::Transport::StrategyTransport as Transport;

#[tokio::main]
async fn main() -> anyhow::Result<()> {
    let Host = ExtensionHost::new(Transport::default()).await?;
    let ExtensionID = Host.LoadExtension(&PathBuf::from("/path/to/extension")).await?;
    Host.activate(&ExtensionID).await?;
    Ok(())
}
```

### Key Dependencies 🧩

| Crate                                                       | Purpose                                                                             |
| ----------------------------------------------------------- | ----------------------------------------------------------------------------------- |
| [`Common`][Common] 🧑🏻‍🏭                                       | Shared telemetry, DTO and error contracts                                           |
| `wasmtime`, `wasmtime-wasi`                                 | `WASM` runtime and WASI support (`wasm` feature)                                    |
| `tonic`, `prost`, `tonic-prost`                             | `gRPC` transport (`grpc` feature)                                                   |
| [`Mist`][Mist] 🌫️                                           | WebSocket JSON-RPC transport (`websocket` feature)                                  |
| `tokio`                                                     | Async runtime                                                                       |
| `serde`, `serde_json`                                       | Manifest, configuration and message serialization                                   |
| `clap`                                                      | CLI parsing for the [`Grove`][Grove] 🌳 binary                                      |
| `bbtree`                                                    | Ordered maps for host and extension state                                           |
| `tracing-subscriber`                                        | Structured logging with plain or JSON output                                        |
| `Lexeme`, `Composite`, `Compositional`, `Console`, `Hosted` | Workspace substrates for lexemes, assembly, composition, logging and host contracts |
| `anyhow`, `thiserror`                                       | Error handling                                                                      |
| `reqwest`                                                   | HTTP client for URL module loading (`wasm` feature)                                 |

---

## Security 🔒

[`Grove`][Grove] 🌳 enforces security at multiple layers:

| Layer              | Mechanism                                                                                                                             |
| ------------------ | ------------------------------------------------------------------------------------------------------------------------------------- |
| **Crate level**    | `#![deny(unsafe_code)]`, `#![warn(missing_docs)]` and `#![warn(clippy::all)]` - no unsafe code permitted                              |
| **Runtime**        | `WASMtime` capability-based isolation - each extension runs in an independent sandbox                                                 |
| **Memory**         | Configurable per-extension memory limits via `WASM::Engine::MemoryManager` (default 512 MB)                                           |
| **Resources**      | `enable_fuel_metering` (default true) plus the epoch ticker enforcing `max_execution_time_ms` (default 30 s)                          |
| **WASI**           | WASI preview1 grants are denied by default; directories, environment variables, arguments and network access are granted explicitly   |
| **Host functions** | Explicit registration through `WASM::Bridge::FunctionExport::HostFunctionRegistry` and typed `HostBridge` signatures                  |
| **Protocol auth**  | `MistTransport` reads `MountainWebSocketSecret` for shared-secret WebSocket auth; the protocol configuration carries only version and endpoint |
| **Type safety**    | Full `Rust` type system across the host-WASM boundary                                                                                 |

---

## Compatibility 🔌

[`Grove`][Grove] 🌳 is designed to be compatible with:

| Target                      | Integration                                                                                                                                                                                |
| --------------------------- | ------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------ |
| [**Cocoon**][Cocoon] 🦋     | Shares the `VS Code` API surface, activation semantics and manifest parsing                                                                                                                |
| **VS Code**                 | Implements `vscode.d.ts` type definitions; supported API versions `1.80.0`-`1.90.0` (current `1.85.0`)                                                                                     |
| [**Mountain**][Mountain] ⛰️ | Integrates via the `GroveService` gRPC protocol defined in `Proto/Grove.proto`, `IPC`, or [`Mist`][Mist] 🌫️                                                                                |
| [**Common**][Common] 🧑🏻‍🏭     | Uses shared telemetry, DTO and error contracts                                                                                                                                             |
| [**Mist**][Mist] 🌫️         | Connects via `MistTransport` for event-driven pub/sub workflows (`websocket` feature)                                                                                                      |
| [**Rest**][Rest] ⛱️         | Owns the compiled `VS Code` tree consumed by [`Cocoon`][Cocoon] 🦋 and [`Sky`][Sky] 🌌; [`Grove`][Grove] 🌳 implements its own API facade and does not read [`Rest`][Rest]'s compiled tree |
| [**Vine**][Vine] 🌿         | Separate gRPC contract between [`Mountain`][Mountain] ⛰️ and [`Cocoon`][Cocoon] 🦋: loopback-only, token-authenticated and optionally TLS-wrapped                                          |
| **Platforms**               | `macOS`, `Linux` and `Windows` (Unix socket vs named pipe IPC)                                                                                                                             |

---

## API Reference 📖

- [Architecture](https://github.com/CodeEditorLand/Grove/tree/Current/Documentation/GitHub/Architecture.md) -
  layer map, transports, runtime limits and CLI modes
- [Deep Dive](https://github.com/CodeEditorLand/Grove/tree/Current/Documentation/GitHub/DeepDive.md) -
  module contracts, activation, API bridge and data flow
- [Element Index](https://github.com/CodeEditorLand/Grove/tree/Current/Documentation/GitHub/README.md) -
  current shape, source map and boundaries
- **[Rust API Documentation](https://rust.documentation.grove.editor.land/)** 📖
- [Library Root](https://github.com/CodeEditorLand/Grove/tree/Current/Configuration/Source/Library.rs) -
  module index and crate attributes
- [Main](https://github.com/CodeEditorLand/Grove/tree/Current/Configuration/Source/Main.rs) -
  binary entry and telemetry initialization
- [CLI Verbs](https://github.com/CodeEditorLand/Grove/tree/Current/Configuration/Source/CLI/Verb.rs) -
  the five-verb command surface
- [Host](https://github.com/CodeEditorLand/Grove/tree/Current/Configuration/Source/Host/Extension/ExtensionHost.rs) -
  extension host controller
- [WASM Runtime](https://github.com/CodeEditorLand/Grove/tree/Current/Configuration/Source/WASM/Engine/Runtime.rs) -
  `WASMtime` engine, store and limits
- [Transport](https://github.com/CodeEditorLand/Grove/tree/Current/Configuration/Source/Transport/Strategy/Transport.rs) -
  `Transport` union and default selection
- [Protocol](https://github.com/CodeEditorLand/Grove/tree/Current/Configuration/Source/Protocol/SpineConnection.rs) -
  `SpineConnection` and `ProtocolConfig`
- [Assembly](https://github.com/CodeEditorLand/Grove/tree/Current/Configuration/Source/Assembly.rs) -
  `Composite::Element_Assembly!` declaration
- [Boundary](https://github.com/CodeEditorLand/Grove/tree/Current/Configuration/Source/Boundary.rs) -
  product-plane boundary gate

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
- [**Mountain**][Mountain] ⛰️ - native desktop shell and backend -
  [GitHub](https://github.com/CodeEditorLand/Mountain)
- [**Cocoon**][Cocoon] 🦋 - `Node.js` extension-host sidecar -
  [GitHub](https://github.com/CodeEditorLand/Cocoon)
- [**Common**][Common] 🧑🏻‍🏭 - shared abstract foundation and telemetry -
  [GitHub](https://github.com/CodeEditorLand/Common)
- [**Mist**][Mist] 🌫️ - pub/sub message bus for event-driven workflows -
  [GitHub](https://github.com/CodeEditorLand/Mist)
- [**Vine**][Vine] 🌿 - gRPC contract between [`Mountain`][Mountain] ⛰️ and
  [`Cocoon`][Cocoon] 🦋 (loopback-only, token-authenticated, optional TLS) -
  [GitHub](https://github.com/CodeEditorLand/Vine)
- [**Rest**][Rest] ⛱️ - compiled `VS Code` tree consumed by
  [`Cocoon`][Cocoon] 🦋 and [`Sky`][Sky] 🌌 -
  [GitHub](https://github.com/CodeEditorLand/Rest)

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

[**Land**][Land] 🏞️ is proud to be an open-source endeavor. Our journey is
significantly supported by the organizations and projects that believe in the
future of open-source software.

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

**Project Maintainers:** Source Open
([Source/Open@Editor.Land](mailto:Source/Open@Editor.Land)) |
[GitHub Repository](https://github.com/CodeEditorLand/Grove) |
[Report an Issue](https://github.com/CodeEditorLand/Grove/issues)

---

## Reference Links 🔗

[Air]: https://github.com/CodeEditorLand/Air
[Cache]: https://github.com/CodeEditorLand/Cache
[Cocoon]: https://github.com/CodeEditorLand/Cocoon
[Common]: https://github.com/CodeEditorLand/Common
[Echo]: https://github.com/CodeEditorLand/Echo
[Editor]: https://github.com/DependencyCodeEditorLand/Editor
[Exchange]: https://github.com/CodeEditorLand/Exchange
[Grove]: https://github.com/CodeEditorLand/Grove
[Land]: https://github.com/CodeEditorLand/Land
[Maintain]: https://github.com/CodeEditorLand/Maintain
[Mist]: https://github.com/CodeEditorLand/Mist
[Mountain]: https://github.com/CodeEditorLand/Mountain
[Rest]: https://github.com/CodeEditorLand/Rest
[SideCar]: https://github.com/CodeEditorLand/SideCar
[Sky]: https://github.com/CodeEditorLand/Sky
[Vine]: https://github.com/CodeEditorLand/Vine
[Water]: https://github.com/CodeEditorLand/Water
[Wind]: https://github.com/CodeEditorLand/Wind
[Worker]: https://github.com/CodeEditorLand/Worker
