eden.search.register_provider({
    id = "smoke",
    name = "Smoke Search",
    search = function(query)
        return {
            {
                path = "C:/results/" .. query .. ".txt",
                is_dir = false,
                display_name = query .. ".txt"
            }
        }
    end
})

eden.commands.register({
    id = "smoke.notify",
    label = "Smoke notification",
    description = "Returns the active directory to the host",
    execute = function(context)
        return {
            type = "notify",
            data = {
                message = context.current_directory or "no directory"
            }
        }
    end
})

eden.context_menu.register({
    id = "smoke.item_action",
    label = "Smoke item action",
    scope = "item",
    execute = function(context)
        return {
            type = "notify",
            data = {
                message = tostring(#context.selected_paths) .. " selected"
            }
        }
    end
})
