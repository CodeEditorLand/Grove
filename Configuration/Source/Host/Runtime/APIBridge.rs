//! # Host::Runtime::APIBridge: the VS Code API bridge
//!
//! ## Contract
//!
//! - `new() -> Self`: builds an empty bridge over a local `VSCodeAPI` facade,
//!   runs `RegisterBuiltinMethods` and returns it.
//! - `NewWithTransport(<Transport>) -> Self`: the same over a
//!   `VSCodeAPI::NewWithTransport` facade, so built-in methods forward their
//!   notifications to Mountain.
//! - `RegisterBuiltinMethods` installs the full built-in surface: `env.*`,
//!   `commands.*`, `extensions.*`, `workspace.*`, `window.*`, `languages.*`,
//!   `tasks.*`, `debug.*`, `scm.*`, `comments.*`, `notebooks.*`, `lm.*`,
//!   `authentication.*`, `tests.*`, `chat.*` and `l10n.*`. Every name is
//!   dispatched through `DispatchBuiltin`, whose ordered typed `Table` routes each
//!   pattern to its one-arm family leaf and calls the matching `VSCodeAPI`
//!   namespace (including async round-trips); `BuiltinMethods::Contains` guards
//!   the lookup before the table.
//! - The built-in surface includes `workspace.fs.*` (readFile/writeFile/stat/
//!   readDirectory/createDirectory/delete/rename/copy), `workspace.encode`/
//!   `decode`, `env.clipboard.readText`/`writeText`, `env.openExternal`,
//!   `env.asExternalUri`, `window.createTreeView`,
//!   `window.registerCustomEditorProvider`, the newer `lm.*` embedding/tool/
//!   ignored-file/MCP entries and the newer `notebooks.*` controller-detection/
//!   kernel-source-action entries.
//! - The built-in surface also includes `api.dispose` (bridge handle disposal)
//!   and `window.progress.report` / `window.progress.end` (progress ids minted
//!   by `window.withProgress`).
//! - Per-object built-ins operate on a handle returned by the matching
//!   create/register call: `window.outputChannel.*`, `window.terminal.*`,
//!   `window.webviewPanel.*`, `window.treeView.*`, `window.quickPick.*`,
//!   `window.inputBox.*`, `window.statusBarItem.*` and
//!   `languages.diagnosticCollection.*`. They update the handle's local state
//!   and forward to the matching namespace/transport where a handler exists.
//! - `env.createTelemetryLogger` returns a handle with
//!   `env.telemetryLogger.logUsage`, `logError`, `dispose`,
//!   `onDidChangeLogLevel` and `entries`; entries are stored in the bridge's
//!   telemetry log.
//! - Event built-ins (`*.onDid*`/`*.onWill*`) record the calling extension in
//!   `event_subscriptions`, call the namespace's `OnDid*` registration and
//!   return a handle object that retains its `Disposable`; disposing that
//!   handle removes the subscription and disposes the namespace registration.
//!   Provider-registration built-ins record `(method, id)` in
//!   `provider_registrations` as an ordered, de-duplicated list of the
//!   registering extensions, deriving the id from the first string argument, an
//!   `id`/`viewId`/`viewType` field, a selector's `language`, or a
//!   deterministic key when none is present.
//! - `commands.registerCommand` / `commands.registerTextEditorCommand` record
//!   the command id in an ordered, de-duplicated list of registering extensions
//!   and register a host-routed command marker locally (so
//!   `commands.getCommands` lists it and the registration is forwarded).
//!   `commands.executeCommand` routes a registered command to its most recent
//!   registering extension's guest through `InvokeProviderCallback(method, id,
//!   "execute", args)` before falling back to Mountain; disposing or
//!   deactivating one owner leaves the other owners routable and keeps the
//!   local marker until the last owner leaves. The marker callback itself is
//!   never executed, so a registered command can no longer shadow Mountain with
//!   a silent `null`.
//! - Create/register built-ins return a JSON handle object (`{ id, handle,
//!   method, dispose: true, ... }`), retain the returned `Disposable` in
//!   `handles` under the handle, and expose `api.dispose` to dispose one handle
//!   (or a list of handles). `RemoveExtension` purges an extension's
//!   subscriptions, provider registrations, commands and handles and disposes
//!   the retained handles when the extension deactivates.
//! - Every handle object also carries `methods`, mapping the guest-facing
//!   method names of that handle type to the per-object built-in names (for
//!   example `outputChannel` handle: `append` -> `window.outputChannel.append`)
//!   so the guest glue can dispatch with the handle as the first argument.
//!   Handle types without per-object built-ins carry an empty object.
//! - `SetEventDispatcher(Some(dispatcher))` wires a live-guest dispatcher:
//!   `EmitEvent(event, payload)` delivers the event to subscribed extensions
//!   through the dispatcher, and `InvokeProviderCallback(provider, id,
//!   callback, args)` routes a provider callback to the registering extension's
//!   guest through `GuestEventDispatcher::CallProvider`.
//! - `DispatchMountainProviderRequest(<Method>, <Args>)` is the transport
//!   adapter for Mountain's `$provide*`/`$prepare*`/`$resolve*`/`$release*`
//!   reverse requests: it maps the ext-host method name to the Grove provider
//!   registration built-in, reads the provider handle from the first argument
//!   (a string or an object with `handle`/`id`), and calls
//!   `InvokeProviderCallback(provider, handle, method, args)` so the
//!   registering guest's `on_request` receives the request. An unmapped method
//!   or a missing handle returns `Ok(None)`.
//! - `RegisterMethod(<Name>, <Description>, <Parameters>, <Returns>, <IsAsync>,
//!   <Handler>) -> Result<()>`: inserts or replaces a custom method, logging a
//!   warning when the name exists; replacing a built-in removes its built-in
//!   dispatch.
//! - `CreateContext(<ExtensionID>) -> Result<APIContext>`: creates a context
//!   with a fresh UUID id and updates `active_contexts`.
//! - `Call(<APICallRequest>) -> Result<APICallResponse>`: returns `success:
//!   false` for an unknown method; otherwise dispatches to the built-in or
//!   registered handler and maps its result into the response.
//! - `MUST` update `APIStats::total_calls`, `successful_calls` and
//!   `avg_latency_us` for every call that reaches `ExecuteMethod`.
//! - Refuses a call to an unregistered method when `api_methods` lacks the name
//!   (mechanism: `match` returning an error response).
//! - Refuses a method with no handler and no built-in when `ExecuteMethod`
//!   finds neither (mechanism: `Result`).
//!
//! ## Limits
//!
//! - Custom handlers are synchronous: async work has to be spawned inside the
//!   handler or registered as a built-in.
//! - `workspace.getConfiguration` returns the cached section snapshot as a JSON
//!   object; live transport refresh is owned by `WorkspaceConfiguration`.
//! - `Session::EmptyCompletionProvider` is an intentional type-level
//!   placeholder: `languages.registerCompletionItemProvider` never uses it for
//!   completion results. Completion requests are routed to the registering
//!   guest through `InvokeProviderCallback` /
//!   `DispatchMountainProviderRequest`.
//! - Event delivery is host-driven: `EmitEvent` is called by the host when an
//!   event occurs; the built-ins themselves only record the subscription and
//!   forward the namespace registration. Without a wired dispatcher,
//!   `EmitEvent` returns an empty result list.
//! - Provider registrations are keyed by the derived provider id (first string
//!   argument, an `id`/`viewId`/`viewType` field, a selector's first
//!   `language`, or a deterministic JSON key for an unnamed selector). Each key
//!   keeps an ordered, de-duplicated owner list: the most recent registrant is
//!   routed, unregistering or deactivating one extension leaves the other
//!   owners routable, and the key is pruned when its last owner leaves. Two
//!   providers from the same extension that derive the same key share one
//!   routing entry, so disposing either removes that extension's route.
//! - Command registrations keep an ordered, de-duplicated owner list per
//!   command id: the most recent owner is the one routed by
//!   `commands.executeCommand`, disposing or deactivating one owner leaves the
//!   others routable, and the local host marker is removed only when the last
//!   owner leaves. The same extension registering the same id twice shares one
//!   entry, so disposing either handle removes that extension's route.
//! - `InvokeProviderCallback` is the host-side entry point for provider
//!   callbacks (`languages.*` providers, `window.registerTreeDataProvider`,
//!   webview view providers, task providers, ...): it resolves the registering
//!   extension and sends a `provider` request through the guest dispatcher.
//!   `DispatchMountainProviderRequest` maps the Mountain ext-host method names
//!   (`$provideCompletionItems`, `$resolveCompletionItem`,
//!   `$releaseCompletionItems`, `$provideTreeChildren`, ...) to that entry
//!   point. The Grove transport here only carries guest -> Mountain calls, so
//!   the inbound transport still has to call `DispatchMountainProviderRequest`
//!   (or `ExtensionHost::DispatchMountainProviderRequest`) for a Mountain
//!   reverse request to reach a guest; no inbound request listener in this
//!   crate calls it yet. The adapter reads the provider handle from the first
//!   argument, so the handle a guest forwards to Mountain must be the Grove
//!   handle (or the derived registration id) recorded for that provider; a
//!   request carrying only a URI or an unrelated id resolves to no registration
//!   and returns `Ok(None)`. The mapping covers the ext-host
//!   `$provide*`/`$prepare*`/`$resolve*`/`$release*` provider methods listed in
//!   `Provider_Registration_Of`, not tree/webview/task/debug/notebook/
//!   comment/test callbacks that Mountain sends without a provider handle.
//!   `$provideTreeChildren` resolves a registration recorded by either
//!   `window.registerTreeDataProvider` or `window.createTreeView` under the
//!   same id/handle.
//! - The `VSCode` namespace facades (`API/VSCode/{Chat,Testing,SCM,Notebooks,`
//!   `Webview,Authentication}Namespace.rs`) are id/label/handle-lifecycle
//!   forwards only: they do not send provider objects, test items/runs/results,
//!   SCM resource groups/quick-diff providers, notebook
//!   content/cells/renderers, webview options/HTML/messages or auth
//!   sign-in/token storage to Mountain (each namespace's Limits says so).
//! - Per-object built-ins take the bridge handle as their first argument; the
//!   guest glue must map a returned handle object's methods to those built-in
//!   names. Quick-pick/input-box live-session events (`onDidAccept`,
//!   `onDidChangeValue`, ...) are not forwarded; their visible/value state is
//!   local to the bridge handle.
//! - Event subscription handles are keyed by the event method's derived id;
//!   disposing one handle removes the extension from that event's subscriber
//!   list even if it registered the same event more than once.
//!
//! ## Hierarchy
//!
//! - `APIBridgeImpl`: the bridge struct, its `Default` impl and the method
//!   categories under `Methods`.
//! - `Arguments`: `Scalar`, `Document`, `Provider` and `Bytes` argument
//!   parsers.
//! - `Contract`: `APIHandler`, `APICall`, `APICallRequest`, `APICallResponse`,
//!   `APIMethodInfo` and `APIStats`.
//! - `Session`: `APIContext`, `BridgeHandle`, `EmptyCompletionProvider` and
//!   `Selection`.
//! - `Test`: the bridge tests.
//!
//! Nothing at this level: declaration file; each category owns its items'
//! contracts.

pub mod APIBridgeImpl;

pub mod Arguments;

pub mod Contract;

pub mod Session;

#[cfg(test)]
mod Test;
