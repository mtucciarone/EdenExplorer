local function executable_argument(value)
    value = value:gsub('([%^&|<>])', '^%1')
    value = value:gsub('"', '""')
    return '"' .. value .. '"'
end

local function search_argument(value)
    value = value:gsub('([%^&|<>])', '^%1')
    if value:find('%s') then
        value = value:gsub('"', '""')
        return '"' .. value .. '"'
    end
    return value
end

local function find_es()
    local configured = os.getenv("EDEN_EVERYTHING_ES")
    if configured and configured ~= "" then
        return configured
    end

    local probe = io.popen("where.exe es.exe 2>nul")
    if probe then
        local path = probe:read("*l")
        probe:close()
        if path and path ~= "" then
            return path
        end
    end

    return "es.exe"
end

local function first_csv_field(line)
    if line:sub(1, 1) ~= '"' then
        return line:match("^[^,]*")
    end

    local result = {}
    local position = 2
    while position <= #line do
        local character = line:sub(position, position)
        if character == '"' then
            if line:sub(position + 1, position + 1) == '"' then
                result[#result + 1] = '"'
                position = position + 2
            else
                break
            end
        else
            result[#result + 1] = character
            position = position + 1
        end
    end
    return table.concat(result)
end

local function result_for_path(path)
    local is_dir = path:sub(-1) == "\\" or path:sub(-1) == "/"
    local clean_path = path:gsub("[\\/]+$", "")
    return {
        path = clean_path,
        is_dir = is_dir,
        display_name = clean_path:match("[^\\/]+$") or clean_path
    }
end

local function search_everything(query)
    if query == "" then
        return {}
    end

    local command = table.concat({
        executable_argument(find_es()),
        "-no-header",
        "-csv",
        "-full-path-and-name",
        "-no-folder-append-path-separator",
        "-n 1000",
        "-timeout 1000",
        "-search",
        search_argument(query),
        "2>nul"
    }, " ")
    local output = io.popen(command)
    if not output then
        return {}
    end

    local results = {}
    for line in output:lines() do
        local path = first_csv_field(line)
        if path and path ~= "" then
            results[#results + 1] = result_for_path(path)
        end
    end
    output:close()
    return results
end

eden.search.register_provider({
    id = "everything",
    name = "Everything",
    search = search_everything
})

local function prompt_everything_search(title, query)
    return {
        type = "prompt_search",
        data = {
            title = title,
            provider_id = "everything",
            initial_query = query
        }
    }
end

eden.commands.register({
    id = "everything.search_current_directory",
    label = "Search current directory with Everything",
    description = "Searches the active directory using Everything",
    execute = function(context)
        local directory = context.current_directory
        if not directory or directory == "" then
            return {
                type = "notify",
                data = { message = "No active directory is available" }
            }
        end
        return prompt_everything_search("Search with Everything: " .. directory, "path:" .. directory)
    end
})

eden.context_menu.register({
    id = "everything.search_selected_path",
    label = "Search selected path with Everything",
    description = "Searches for the selected file or folder in Everything",
    scope = "item",
    execute = function(context)
        local selected = context.selected_paths and context.selected_paths[1]
        if not selected then
            return {
                type = "notify",
                data = { message = "Select a file or folder first" }
            }
        end
        return prompt_everything_search("Search with Everything: " .. selected, "path:" .. selected)
    end
})

eden.context_menu.register({
    id = "everything.search_current_directory",
    label = "Search current directory with Everything",
    description = "Searches the active directory using Everything",
    scope = "background",
    execute = function(context)
        local directory = context.current_directory
        if not directory or directory == "" then
            return {
                type = "notify",
                data = { message = "No active directory is available" }
            }
        end
        return prompt_everything_search("Search with Everything: " .. directory, "path:" .. directory)
    end
})
