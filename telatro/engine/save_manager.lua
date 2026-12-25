require "love.system"
require "love.timer"
require 'love.filesystem'
require "engine/object"
require "engine/string_packer"

-- Web-safe version of Telatro-master 3/engine/save_manager.lua.
-- love.js does not support love.thread channels reliably, so requests run synchronously
-- while keeping the exact same file layout and save semantics as Telatro-master 3.
function save_request(request)
    if not request then return end

    --Saves progress for settings, unlocks, alerts and discoveries
    if request.type == 'save_progress' then
        if not request.save_progress or not request.save_progress.SETTINGS then return end
        local prefix_profile = (request.save_progress.SETTINGS.profile or 1)..''
        if not love.filesystem.getInfo(prefix_profile) then love.filesystem.createDirectory(prefix_profile) end
        prefix_profile = prefix_profile..'/'

        if not love.filesystem.getInfo(prefix_profile..'meta.jkr') then
            love.filesystem.append(prefix_profile..'meta.jkr', 'return {}')
        end

        local ok, meta = pcall(STR_UNPACK, get_compressed(prefix_profile..'meta.jkr') or 'return {}')
        if not ok or type(meta) ~= 'table' then meta = {} end
        meta.unlocked = meta.unlocked or {}
        meta.discovered = meta.discovered or {}
        meta.alerted = meta.alerted or {}

        local _append = false

        for k, v in pairs(request.save_progress.UDA or {}) do
            if string.find(v, 'u') and not meta.unlocked[k] then
                meta.unlocked[k] = true
                _append = true
            end
            if string.find(v, 'd') and not meta.discovered[k] then
                meta.discovered[k] = true
                _append = true
            end
            if string.find(v, 'a') and not meta.alerted[k] then
                meta.alerted[k] = true
                _append = true
            end
        end
        if _append then pcall(compress_and_save, prefix_profile..'meta.jkr', STR_PACK(meta)) end

        pcall(compress_and_save, 'settings.jkr', request.save_progress.SETTINGS)
        if request.save_progress.PROFILE then
            pcall(compress_and_save, prefix_profile..'profile.jkr', request.save_progress.PROFILE)
        end

    --Saves the settings file
    elseif request.type == 'save_settings' then
        if request.save_settings then
            pcall(compress_and_save, 'settings.jkr', request.save_settings)
        end
        if request.profile_num and request.save_profile then
            local prefix_profile = request.profile_num..''
            if not love.filesystem.getInfo(prefix_profile) then love.filesystem.createDirectory(prefix_profile) end
            pcall(compress_and_save, prefix_profile..'/profile.jkr', request.save_profile)
        end

    --Saves the metrics file
    elseif request.type == 'save_metrics' then
        if request.save_metrics then
            pcall(compress_and_save, 'metrics.jkr', request.save_metrics)
        end

    --Saves any notifications
    elseif request.type == 'save_notify' then
        local prefix_profile = (request.profile_num or 1)..''
        if not love.filesystem.getInfo(prefix_profile) then love.filesystem.createDirectory(prefix_profile) end
        prefix_profile = prefix_profile..'/'

        if not love.filesystem.getInfo(prefix_profile..'unlock_notify.jkr') then
            love.filesystem.append(prefix_profile..'unlock_notify.jkr', '')
        end
        local unlock_notify = get_compressed(prefix_profile..'unlock_notify.jkr') or ''

        if request.save_notify and not string.find(unlock_notify, request.save_notify) then
            pcall(compress_and_save, prefix_profile..'unlock_notify.jkr', unlock_notify..request.save_notify..'\n')
        end

    --Saves the run
    elseif request.type == 'save_run' then
        if not request.save_table then return end
        local prefix_profile = (request.profile_num or 1)..''
        if not love.filesystem.getInfo(prefix_profile) then love.filesystem.createDirectory(prefix_profile) end
        prefix_profile = prefix_profile..'/'

        pcall(compress_and_save, prefix_profile..'save.jkr', request.save_table)
    end
end
