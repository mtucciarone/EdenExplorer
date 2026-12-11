local function shell_argument(value)
    value = value:gsub('([%^&|<>])', '^%1')
    value = value:gsub('"', '""')
    return '"' .. value .. '"'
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
        shell_argument(find_es()),
        "-no-header",
        "-csv",
        "-full-path-and-name",
        "-no-folder-append-path-separator",
        "-n 1000",
        "-timeout 1000",
        "-search",
        shell_argument(query),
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
