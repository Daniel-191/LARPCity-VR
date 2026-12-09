"""Build the offline desktop instrument with Zig 0.13.0 (pass its executable path)."""
import base64
from pathlib import Path
import subprocess
import sys
import tempfile

root = Path(__file__).resolve().parents[1]
desktop = root / "desktop"
with tempfile.TemporaryDirectory() as temp:
    wasm = Path(temp) / "camera.wasm"
    subprocess.run([sys.argv[1], "cc", "-target", "wasm32-wasi", "-mexec-model=reactor",
                    "-Os", "-Wl,--strip-all", "-Wl,--export=desktop_camera", "-Ivendor/include",
                    "-Isrc", "desktop/camera.c", "src/cockpit.c", "src/seated_view.c",
                    "-o", str(wasm)], cwd=root, check=True)
    page = (desktop / "template.html").read_text()
    for key, data in [("CAMERA_BYTES", base64.b64encode(wasm.read_bytes()).decode()),
                      ("SIMULATION_JS", (desktop / "simulation.js").read_text()),
                      ("DISPLAY_JS", (desktop / "display.js").read_text())]:
        page = page.replace("/*"+key+"*/", data)
    (root / "Play" / "Free-Roam.html").write_text(page)
