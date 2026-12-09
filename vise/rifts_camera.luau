local MenuBridge = require("menu_bridge")
local bridge = MenuBridge.new()

-- vise-menu keeps the last selection and numbers selections from 1 again every game session,
-- so menu_bridge's "only higher numbers" rule can ignore every click after a restart. Remember
-- the selection that was already there at load and react to any selection number after it.
local function current_selection()
    if not (vise.menu and vise.menu.poll_cmd) then return nil, nil end
    local raw = vise.menu.poll_cmd()
    if type(raw) ~= "string" or #raw == 0 then return nil, nil end
    return MenuBridge.parse_command(raw), raw
end
local stale = current_selection()
local seen_seq = stale and stale.seq or nil

local function poll()
    local cmd, raw = current_selection()
    if not cmd or cmd.seq == seen_seq then return end
    seen_seq = cmd.seq
    bridge._last_seq = cmd.seq - 1
    bridge:dispatch_command_json(raw)
end

local page = bridge:add_menu("larpcity_rifts", "Rift S VR 0.2", "Free-roam camera diagnostics")
local samples = 0

local function finite(x)
    return type(x) == "number" and x == x and math.abs(x) < math.huge
end

local function snapshot()
    if not vise.native.available() then
        return "Camera unavailable - enter free roam"
    end
    local pos, x, y, z = pcall(vise.native.call, "CAMERA::GET_GAMEPLAY_CAM_COORD", "->v3")
    local rot, pitch, roll, yaw = pcall(vise.native.call, "CAMERA::GET_GAMEPLAY_CAM_ROT", "i32->v3", 2)
    local fov_ok, fov = pcall(vise.native.call, "CAMERA::GET_GAMEPLAY_CAM_FOV", "->f32")
    if not pos or not (finite(x) and finite(y) and finite(z)) then return "Camera position unavailable" end
    if not rot or not (finite(pitch) and finite(roll) and finite(yaw)) then return "Camera rotation unavailable" end
    if not fov_ok or not finite(fov) or fov <= 0 or fov >= 180 then return "Camera FOV unavailable" end
    vise.log(string.format("[Rift S] #%d position=(%.3f, %.3f, %.3f) rotation_rad=(%.3f, %.3f, %.3f) fov_deg=%.1f",
        samples, x, y, z, pitch, roll, yaw, fov))
    return string.format("Yaw %.1f deg | FOV %.1f deg", math.deg(yaw), fov)
end

local function sample(label_id)
    samples += 1
    vise.log("[Rift S] camera sample requested #" .. tostring(samples))
    local message = snapshot()
    page:set_label(label_id, string.format("#%d %s", samples, message))
    vise.log("[Rift S] " .. message)
    if not bridge:sync() then vise.log("[Rift S] menu update failed") end
end

page:add_action("sample", "Sample game camera", "Select again after looking around", function()
    sample("sample")
end)

-- Build 1.0.2.1 uses radians for relative heading, pitch and GET_GAMEPLAY_CAM_ROT.
-- Wait 20 ticks after a turn, then log the measured yaw change and sample the camera.
local pending = nil -- { ticks = n, label = id, yaw0 = radians }
local function relative()
    local ok_h, h = pcall(vise.native.call, "CAMERA::GET_GAMEPLAY_CAM_RELATIVE_HEADING", "->f32")
    local ok_p, p = pcall(vise.native.call, "CAMERA::GET_GAMEPLAY_CAM_RELATIVE_PITCH", "->f32")
    return (ok_h and finite(h)) and h or 0, (ok_p and finite(p)) and p or 0
end
local function current_yaw()
    local ok, _, _, yaw = pcall(vise.native.call, "CAMERA::GET_GAMEPLAY_CAM_ROT", "i32->v3", 2)
    return ok and finite(yaw) and yaw or nil
end
local function turn_then_sample(label_id, d_heading, pitch)
    if not vise.native.available() then
        page:set_label(label_id, "Camera unavailable - enter free roam")
        bridge:sync()
        return
    end
    local h, p = relative()
    local target_h = h + d_heading
    if target_h > math.pi then target_h -= 2 * math.pi end
    local target_p = pitch == nil and p or pitch
    local yaw0 = current_yaw()
    local ok = pcall(vise.native.call, "CAMERA::_CUT_GAMEPLAY_CAM_TO_RELATIVE_HEADING_AND_PITCH", "f32,f32->", target_h, target_p)
    vise.log(string.format("[Rift S] turn: relative heading %.2f -> %.2f, pitch %.2f -> %.2f (call ok=%s)",
        h, target_h, p, target_p, tostring(ok)))
    pending = { ticks = 20, label = label_id, yaw0 = yaw0 }
end

page:add_action("turn", "Turn camera 90 deg, then sample", "Turns the gameplay camera itself", function()
    turn_then_sample("turn", math.pi / 2, nil)
end)
page:add_action("tilt", "Tilt camera down, then sample", "Points the camera 25 deg down", function()
    turn_then_sample("tilt", 0, math.rad(-25))
end)

if bridge:sync(true) then
    vise.log("[Rift S] 0.2 camera sampler ready")
else
    vise.log("[Rift S] 0.2 menu publication failed")
end
vise.on_tick(function()
    poll()
    if pending then
        pending.ticks -= 1
        if pending.ticks <= 0 then
            local job = pending
            pending = nil
            local yaw1 = current_yaw()
            if job.yaw0 and yaw1 then
                local turned = math.deg(yaw1 - job.yaw0)
                if turned > 180 then turned -= 360 elseif turned < -180 then turned += 360 end
                vise.log(string.format("[Rift S] turn: camera yaw changed by %.1f deg", turned))
            end
            sample(job.label)
        end
    end
end)
