"""Run with Python 3, a Luau CLI, and VISE v0.3.1's menu_bridge.luau."""
import subprocess
import sys
import tempfile
from pathlib import Path

root = Path(__file__).resolve().parents[1]
bridge = Path(sys.argv[2]).read_text()
script = (root / "vise/rifts_camera.luau").read_text()
prelude = """
local seq, available, calls, published, tick = 1, true, 0, "", nil
local vise = {
    menu = {
        poll_cmd = function() return string.format('{"seq":%d,"type":"action","menu_id":"larpcity_rifts","item_id":"sample"}', seq) end,
        sync = function(json) published = json return true end,
    },
    native = {
        available = function() return available end,
        call = function(name)
            calls += 1
            if name == "CAMERA::GET_GAMEPLAY_CAM_FOV" then return 60 end
            return 1, 2, 3
        end,
    },
    log = function() end,
    on_tick = function(fn) tick = fn end,
}
"""
checks = """
tick()
assert(calls == 0)
seq += 1
tick()
assert(calls == 3 and string.find(published, "#1 Yaw", 1, true))
tick()
assert(calls == 3)
available = false
seq += 1
tick()
assert(string.find(published, "#2 Camera unavailable", 1, true))
"""
with tempfile.TemporaryDirectory() as directory:
    path = Path(directory) / "menu_test.luau"
    path.write_text(prelude + "\nlocal function require(_)\n" + bridge + "\nend\n" + script + checks)
    subprocess.run([sys.argv[1], str(path)], check=True)
