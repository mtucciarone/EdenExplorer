# EdenExplorer plugins

Plugins live in subdirectories of the local EdenExplorer data directory:

```text
%LOCALAPPDATA%\ExplorerEden\plugins\everything\
    plugin.toml
    main.lua
```

Each plugin is loaded by the separate `eden-plugin-host` process. The host
loads Lua with `mlua` and communicates with EdenExplorer using a versioned JSON
line protocol. A plugin cannot access `MainWindow`, egui, or EdenExplorer's
internal Rust data structures.

## Manifest

```toml
name = "Everything Search"
version = "1.0.0"
entry = "main.lua"
api_version = 1
```

## Search providers

The first host API lets a plugin register a search provider. The callback
receives a query and returns a Lua array of results:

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

The Everything plugin will replace the example callback with an invocation of
the user's Everything installation and map its output to these result fields.
The host returns paths and metadata to EdenExplorer; opening and navigating to
those paths remains an EdenExplorer operation.
