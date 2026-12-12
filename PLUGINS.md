# EdenExplorer Plugins

EdenExplorer plugins are external integrations that can add capabilities such
as search providers, command integrations, and connections to other desktop
tools. The first plugin capability is search-provider registration, which is
intended to support integrations such as Everything Search.

Plugins are installed and configured by placing files in the EdenExplorer data
directory. The Settings window includes a Plugins tab that lists installed
plugins, contribution status, providers, and commands.

## Current status

The plugin system currently provides:

- A separate `eden-plugin-host` process for each plugin.
- Lua 5.4 scripting through `mlua`.
- `plugin.toml` manifest loading.
- Versioned JSON-lines communication between EdenExplorer and the host.
- Lua search-provider registration.
- Declarative commands and item/background context actions.
- Context actions can open the EdenExplorer search surface with a prefilled
  query for the user to edit before searching.
- Structured search-result responses.
- Virtual result tabs for plugin-returned paths.
- Persistent enable/disable management for installed plugins.

Disabled plugins are recorded in
`%LOCALAPPDATA%\ExplorerEden\disabled_plugins.json`. Enablement changes take
effect after restarting EdenExplorer so plugin hosts have a deterministic
lifecycle.

## Installation location

On Windows, install a plugin under:

```text
%LOCALAPPDATA%\ExplorerEden\plugins\<plugin-id>\
```

For example:

```text
%LOCALAPPDATA%\ExplorerEden\plugins\everything\
    plugin.toml
    main.lua
```

The plugin directory name is used as the plugin ID when EdenExplorer tracks
registered providers. Use a stable, lowercase directory name.

The `eden-plugin-host.exe` executable must be beside `EdenExplorer.exe`:

```text
EdenExplorer.exe
eden-plugin-host.exe
```

During development, both binaries are normally in `target\debug\` or
`target\release\` after building the project.

## Plugin manifest

Every plugin must contain a `plugin.toml` file:

```toml
name = "Everything Search"
version = "1.0.0"
entry = "main.lua"
api_version = 1
```

Fields:

| Field | Required | Description |
| --- | --- | --- |
| `name` | Yes | Human-readable plugin name. |
| `version` | Yes | Plugin version chosen by the author. |
| `entry` | Yes | Lua file relative to the plugin directory. |
| `api_version` | Yes | EdenExplorer plugin API version. Current value: `1`. |

EdenExplorer skips plugins with missing, invalid, or unsupported manifests.

## Lua entry point

The entry script receives the global `eden` table. Currently it exposes the
`eden.search` namespace:

```lua
eden.search.register_provider({
    id = "everything",
    name = "Everything",
    search = function(query)
        return {
            {
                path = "C:/example/result.txt",
                is_dir = false,
                display_name = "result.txt"
            }
        }
    end
})
```

### `eden.search.register_provider`

Registers a search provider with EdenExplorer.

Required fields:

- `id`: provider ID, unique within the plugin.
- `name`: display name.
- `search`: function receiving one string argument, the search query.

The callback must return an array of result tables. Each result must contain a
`path` field and may contain:

- `is_dir`: Boolean indicating whether the result is a directory. Defaults to
  `false`.
- `display_name`: Optional display name. EdenExplorer can derive one from the
  path when it is absent.

Example:

```lua
eden.search.register_provider({
    id = "my-index",
    name = "My Index",
    search = function(query)
        if query == "" then
            return {}
        end

        return {
            {
                path = "C:/indexed/" .. query,
                is_dir = false,
                display_name = query
            }
        }
    end
})
```

## Building an Everything plugin

An Everything plugin should do three things:

1. Register a provider named `everything`.
2. Pass the query to the user's Everything installation using a supported
   Everything integration method.
3. Convert each returned path into an EdenExplorer result table.

The integration method is intentionally left to the plugin. Depending on the
Everything installation, a plugin may use its command-line interface, an HTTP
interface, or another supported client interface. The plugin should not assume
that Everything is installed at one fixed path.

The repository includes a working example under `plugins/everything/`. Copy
that directory to the local plugin directory to install it. The plugin looks
for `es.exe` on `PATH`; set `EDEN_EVERYTHING_ES` when `es.exe` is installed
elsewhere. Everything must be installed and running for searches to return
results.

The shape of the plugin is:

```lua
local function search_everything(query)
    -- Invoke the user's Everything installation here.
    -- Parse its output into EdenExplorer result tables.
    return {}
end

eden.search.register_provider({
    id = "everything",
    name = "Everything",
    search = search_everything
})
```

Do not return Everything-specific objects. Return plain result tables so the
plugin remains independent from EdenExplorer's internal Rust types.

## Host process and protocol

EdenExplorer starts one `eden-plugin-host` process per installed plugin. The
host loads the manifest and Lua entry script, then communicates through JSON
objects separated by newlines.

Messages from the host include:

```json
{"type":"Ready"}
```

```json
{
  "type": "RegisterSearchProvider",
  "data": {
    "id": "everything",
    "name": "Everything"
  }
}
```

```json
{
  "type": "SearchResults",
  "data": {
    "request_id": 7,
    "results": [
      {
        "path": "C:/example/result.txt",
        "is_dir": false,
        "display_name": "result.txt"
      }
    ]
  }
}
```

Requests from EdenExplorer include:

```json
{
  "type": "Search",
  "data": {
    "provider_id": "everything",
    "query": "report",
    "request_id": 7
  }
}
```

The protocol is an implementation detail for plugin authors using Lua. It is
versioned so the host API can evolve without exposing EdenExplorer's internal
architecture.

## Error handling

Plugin errors are reported by the plugin host and do not intentionally panic
the main EdenExplorer process. A plugin should return an empty result list for
an ordinary query with no matches and reserve errors for failures such as an
unavailable external service or malformed response data.

The host process is terminated when EdenExplorer exits. A plugin must not rely
on process-global state surviving an EdenExplorer restart.

## Security model

Plugins run outside the main EdenExplorer process, which protects the main UI
from a plugin crash. This is process isolation, not a complete security
sandbox. A Lua plugin should be treated as trusted code because it may be able
to use the capabilities available to its host process.

Only install plugins from sources you trust. Future versions may add declared
capabilities and stronger Windows process restrictions.

## Development workflow

Build both binaries:

```powershell
cargo build --bins
```

Create a plugin directory under the local plugin directory with `plugin.toml`
and `main.lua`, then start EdenExplorer. During development, the plugin host
can also be run directly:

```powershell
cargo run --bin eden-plugin-host -- path\to\plugin
```

The host writes protocol messages to standard output and reads requests from
standard input. Keep standard output reserved for protocol messages when
debugging a plugin; diagnostic output should go to standard error.

The repository contains a minimal host smoke-test plugin under
`tests/fixtures/plugin_smoke/`.

## Compatibility guidance

Plugin authors should:

- Set `api_version = 1` in the manifest.
- Keep provider IDs stable.
- Return ordinary serializable Lua tables.
- Avoid depending on EdenExplorer UI layout or internal Rust names.
- Handle missing external applications gracefully.
- Keep searches cancellable or bounded once cancellation is exposed by a
  future API version.

The plugin API is intentionally small at this stage. New capabilities should
be added as explicit host APIs rather than exposing internal application state.
