# EdenExplorer Plugin Architecture

## Status

This document describes the target plugin architecture. The current Lua host
and Everything search-provider implementation are an experimental foundation;
they do not yet implement every contribution described here.

## Concept

EdenExplorer plugins should behave more like REAPER VST/VSTi modules than like
independent applications. A plugin contributes capabilities to EdenExplorer's
existing surfaces, while EdenExplorer remains responsible for application
state, layout, rendering, navigation, and side effects.

Plugins must not draw arbitrary egui widgets or access `MainWindow` internals.
They register declarative contributions and respond to bounded host requests.
This keeps plugins useful across UI changes and prevents the main application
from becoming coupled to every external integration.

```text
Plugin implementation
    |
    | registered capabilities and host actions
    v
Plugin registry
    |
    +--> topbar and command menu
    +--> command palette and hotkeys
    +--> file and directory context menus
    +--> navigation/sidebar contributions
    +--> settings and diagnostics
    +--> virtual result tabs
```

## Process model

Each plugin runs in its own `eden-plugin-host` process. The host loads the Lua
entry script with `mlua` and communicates with EdenExplorer through a
versioned, line-oriented protocol.

```text
EdenExplorer
    |
    | versioned protocol
    v
eden-plugin-host.exe
    |
    v
plugin/main.lua
```

The main process owns the plugin registry and translates plugin requests into
existing EdenExplorer actions. The host owns Lua execution and plugin-specific
integration logic.

Process separation provides crash containment and keeps Lua types out of the
main application. It is not a complete security sandbox; plugins remain
trusted code unless stronger Windows process restrictions are added.

## Plugin lifecycle

1. EdenExplorer discovers plugin directories under the local application data
   directory.
2. It validates each `plugin.toml` manifest and API version.
3. It starts one host process for each valid plugin.
4. The host loads the Lua entry script.
5. The script registers its capabilities.
6. EdenExplorer adds those capabilities to its registries.
7. User actions invoke the registered contribution through the host protocol.
8. EdenExplorer converts the result into native application actions.
9. The host is stopped when EdenExplorer exits or the plugin is disabled.

Plugin registration should be deterministic and idempotent. A plugin reload
must replace its previous contributions rather than duplicate them.

## Manifest

The manifest identifies a plugin and declares its API compatibility:

```toml
name = "Everything Search"
version = "1.0.0"
entry = "main.lua"
api_version = 1
```

Future manifests may declare capabilities and permissions:

```toml
[capabilities]
commands = true
context_actions = true
search_providers = true

[permissions]
processes = ["es.exe"]
filesystem_read = true
```

Permissions should be explicit before plugins are distributed to third
parties. The initial trusted-plugin model may treat these as declarations and
diagnostic information rather than a full sandbox.

## Contribution types

### Commands

Commands are the primary extension point. A command has a stable ID, display
metadata, optional shortcut metadata, and an execution callback.

```lua
eden.commands.register({
    id = "everything.search_current_directory",
    label = "Search this directory with Everything",
    description = "Search the current directory using Everything",
    execute = function(context)
        return search_everything(context.current_directory)
    end
})
```

EdenExplorer may expose commands through the topbar overflow menu, a command
palette, configurable hotkeys, or other existing command surfaces. The plugin
does not choose a specific widget or layout.

### Context actions

Context actions appear when their declared target and predicate match the
current file or directory selection:

```lua
eden.context.register_action({
    id = "everything.search_selection",
    label = "Search Everything for selection",
    targets = { "file", "directory" },
    execute = function(context)
        return search_everything(context.selected_paths)
    end
})
```

The host context should include only serializable data:

```lua
{
    current_directory = "C:/Projects",
    selected_paths = { "C:/Projects/report.docx" },
    active_tab_id = 4
}
```

It must not expose Rust references, egui handles, HWND values, or mutable
application objects.

### Toolbar and navigation contributions

Plugins may optionally request a toolbar or sidebar action. These are still
declarative contributions:

```lua
eden.toolbar.register({
    id = "everything.search",
    label = "Everything",
    icon = "search",
    command = "everything.search_current_directory"
})
```

The host should validate icon names and placement hints against EdenExplorer's
known icon and layout systems. Plugins should not submit arbitrary SVG,
coordinates, or widget trees as part of the first API.

### Settings

Plugins may declare settings that EdenExplorer renders using its existing
settings controls:

```lua
eden.settings.register({
    id = "everything.es_path",
    label = "Everything command-line path",
    type = "path",
    default = "es.exe"
})
```

The host provides the setting value to the plugin callback. Persistence,
validation, reset behavior, and theme-consistent rendering remain
EdenExplorer responsibilities.

### Result views

Plugins that return collections of files should request a virtual result view
rather than modifying the active directory listing:

```lua
return {
    type = "open_results",
    title = "Everything results",
    provider_id = "everything",
    results = {
        {
            path = "C:/Projects/report.docx",
            is_dir = false,
            display_name = "report.docx"
        }
    }
}
```

The result view should support normal EdenExplorer operations such as opening,
revealing, selecting, copying paths, and opening results in tabs. It should
remain distinct from the existing directory quick-filter, which intentionally
filters only the current directory's already-loaded items.

Context actions that need user input should return a search prompt action with
an optional initial query. EdenExplorer owns the input surface and sends the
final query through the registered provider before creating the result view.

## Everything integration

Everything is the reference plugin for this architecture.

It should contribute:

- `Search Everything for selection` context action.
- `Search this directory with Everything` command.
- Optional topbar or overflow-menu action.
- Optional configurable `es.exe` path.
- A virtual result view for returned Everything paths.

The plugin should use Everything's command-line interface or SDK from its own
host process and return plain result records. It should not add Everything
logic to EdenExplorer's filesystem scanner or directory filter.

## Protocol boundaries

Protocol messages should contain stable, serializable data:

- Plugin and contribution IDs.
- Strings, booleans, numbers, paths, and arrays of records.
- Request IDs for asynchronous operations.
- Explicit action and error types.

Protocol messages should not contain:

- Rust type names as an implicit API.
- egui objects.
- Raw pointers or HWND values.
- Borrowed references.
- Internal enum layouts that are not versioned.

Every request that may take noticeable time should have a request ID. The
protocol should support cancellation, timeout reporting, and stale-result
rejection before asynchronous plugin work is considered production-ready.

## Error and failure behavior

- A malformed plugin manifest must not prevent other plugins from loading.
- A plugin startup error should appear in plugin diagnostics.
- A crashed host should mark only that plugin unavailable.
- A timed-out request should be cancellable or ignored when its response is
  stale.
- Plugin errors should be visible to the user without panicking EdenExplorer.
- Plugin output must be separated from protocol output; diagnostics belong on
  stderr or a structured error message.

## UI ownership rules

EdenExplorer owns:

- Layout and widget rendering.
- Theme and accessibility behavior.
- Keyboard focus and input routing.
- Navigation and tab state.
- File operations and Windows integration.
- Persistence of plugin settings.

Plugins own:

- External service integration.
- Query construction and response parsing.
- Plugin-specific business rules.
- Declared command and context-action behavior.

This division gives users a native EdenExplorer experience while allowing
plugins to integrate tools that EdenExplorer does not need to understand.

## Implementation phases

### Phase 1: current foundation

- Separate Lua host process.
- Manifest discovery.
- Versioned protocol.
- Search-provider registration.
- Basic Plugins settings tab.

### Phase 2: contribution registry

- Stable command registry.
- Lua `register_command` API.
- Topbar and command-menu rendering.
- Context-action registry and predicates.
- Plugin diagnostics and reload behavior.

### Phase 3: native result integration

- Virtual result-tab model.
- Plugin result actions mapped to native EdenExplorer actions.
- Request cancellation and stale-result handling.
- Everything plugin integrated through commands and context menus.

### Phase 4: ecosystem support

- Plugin enable/disable controls.
- Declared permissions and capability warnings.
- Plugin-specific settings persistence.
- API compatibility checks and migration guidance.
- Packaging and distribution guidance.

## Non-goals for the initial system

- Arbitrary plugin-owned egui windows.
- Direct mutation of `MainWindow` or `TabView`.
- A plugin marketplace.
- Untrusted-code security guarantees.
- Replacing the existing current-directory quick-filter.

The initial goal is a small, stable contribution API that makes integrations
like Everything feel native without making EdenExplorer's core depend on them.
