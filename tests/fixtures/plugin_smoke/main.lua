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
