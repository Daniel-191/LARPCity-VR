local bridge = require("menu_bridge").new()
-- Drain the previous selection while the bridge has no registered actions.
if vise.menu and vise.menu.poll_cmd then bridge:poll() end

local page = bridge:add_menu("larpcity_rifts", "Rift S VR 0.1", "Free-roam camera diagnostics")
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

page:add_action("sample", "Sample game camera", "Select again after looking around", function()
    samples += 1
    vise.log("[Rift S] camera sample requested #" .. tostring(samples))
    local message = snapshot()
    page:set_label("sample", string.format("#%d %s", samples, message))
    vise.log("[Rift S] " .. message)
    if not bridge:sync() then vise.log("[Rift S] menu update failed") end
end)

if bridge:sync(true) then
    vise.log("[Rift S] 0.1 camera sampler ready")
else
    vise.log("[Rift S] 0.1 menu publication failed")
end
vise.on_tick(function()
    bridge:poll()
end)
