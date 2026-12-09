# LarpCity Rift S VR · 0.3

Offline free roam on Windows x64, targeting Daniel’s Oculus Rift S and LarpCity community runner. Story missions are outside scope. This checkpoint contains a headset probe, a standalone stereo sample, a VISE camera reader and reusable seated recenter math. The game and headset are still independent.

## Play the v0.3 desktop prototype

Open **Free-Roam.html** directly in a desktop browser. Walk forward to the orange car's driver door with W, then press E to enter. W accelerates, S slows the car and then reverses it, A/D steer, and Space brakes. Drag or use arrow keys to look around. J/L lean sideways while seated. R centres your view and E exits alongside the stopped car. Stereo shows a separate image for each simulated eye.

The yard is a synthetic camera test scene. The vehicle uses simple kinematics; cones and buildings are visual landmarks. Camera poses, seat height and eye spacing are fixtures. The simulated eye pair runs through the project's C cockpit code compiled to WebAssembly. The HTML embeds its runtime and assets so it can run offline. Real game rendering and Rift S tracking still need integration.

Project checkpoint: v0.3.0. For development, edit desktop/simulation.js (movement), desktop/camera.c (pose adapter) or desktop/display.js (input and drawing). Regenerate the single-file page with `python desktop/build.py /path/to/zig` using Zig 0.13.0. Run `node tests/desktop_test.cjs` to check the driving sequence and compiled camera. Run `python tests/desktop_browser.py /path/to/chromium` with Playwright installed to exercise the browser controls.

## Parked-car camera checkpoint

Open **Cockpit-Replay.html** in a desktop or phone browser. It contains five simulated poses, with separate views of the dashboard and a distant road sign. The same native C camera code generates every projection. Recentring from the turned pose restores the neutral view. Eye spacing and field of view in this fixture are illustrative.

**src/cockpit.c** builds two world-to-eye matrices and separate off-centre projection matrices using each eye's supplied OpenXR pose and field of view. The vehicle seat anchor is independent of headset movement. A failed tracking or geometry check rejects the pair together. Inputs use metres, right-handed OpenXR coordinates and finite near/far planes; conversion from the actual runner coordinates belongs in the future renderer adapter.

The v0.2.0 checkpoint is a local Git commit and tag. Remaining integration work includes obtaining actual runtime views at predicted display time, locating a supported per-eye game render path, mapping the game's units and axes, and submitting game images to the compositor. The v0.1 Windows tools below are still available for later.

## First run on Windows

1. Extract the whole archive to a writable folder. Connect the Rift S and confirm the Meta/Oculus PC software shows it as ready. Close other VR apps. Double-click **Check-Rift-S.cmd**. It uses the active OpenXR runtime, prints the runtime-reported headset name and both recommended eye texture sizes, and writes **rift-report.txt** alongside the script. It also looks for the earlier runner layout. For a custom folder, drag the runner's bin folder onto the script. A missing runner entry is independent of the headset result. No compiler or Python installation is needed.
2. If the runtime connection fails, check the active OpenXR runtime setting in your PC VR software. If the runtime connects but headset detection fails, check the Rift S USB and DisplayPort status. The probe creates no session, so it does not show a scene.
3. Optional visual test: start **Try-Stereo-Cubes.cmd**, put on the headset and lean sideways. The bundled Khronos hello_xr sample should show a tracked test scene. Close the sample before starting the game. The sample additionally imports the Vulkan loader and Microsoft Visual C++ x64 runtime even in D3D11 mode. If Windows reports a missing DLL, record its name. The probe can be run independently.
4. Camera check: the script targets VISE v0.3.1 / game profile 1.0.2.1. Confirm your versions before using it. Copy **vise/rifts_camera.luau** into **%LOCALAPPDATA%\CNF-Larp-Community\bin\scripts\** (or scripts beside your larp.exe). The existing scripts/lib/menu_bridge.luau must be present. Open free roam and select **Extensions & Custom Menus → Rift S VR 0.1 → Sample game camera**. Turn the game camera and select again. The counter and yaw should change. The runner’s vise.log also records position, rotation and FOV. Remove this single script and restart to uninstall. No function keys are assigned.

## Development handoff

The archive contains a Git working tree on main, with tags v0.1.0, v0.2.0 and v0.3.0. Keep future changes in this project. The headset probe is src/probe.c. Rebuild with build.cmd in an x64 Visual Studio Developer Command Prompt. src/seated_view.c converts each eye from OpenXR reference space into a recentered seated space, retaining eye separation and height changes. Call it only with valid tracked poses and normalized quaternions. Its axes are still OpenXR axes. The game-space scale, axes, cockpit anchor and camera ownership need on-device validation.

Verification completed in the development workspace: cross-compiled the x64 Windows probe, checked its executable and DLL imports, ran the seated transform test, validated the Luau against the pinned VISE native profile, and exercised the menu through the real v0.3.1 bridge with mocked host calls. Windows loading, Rift S runtime behavior and the in-game menu require a machine test.

Next checkpoint: collect rift-report.txt, whether the cube scene tracks, two Rift S camera log samples, and your VISE/game versions. Then check the runner’s documented renderer interface for a way to render both eyes at one simulation time. An overlay or readable camera pose alone cannot provide that. Choose a graphics binding after identifying the runner backend. First integration target is a parked car with independent head-look and stable stereo. Confirm instrument-panel depth while leaning and ensure looking sideways does not turn the steering.

## Reproduce local checks

Using the VISE v0.3.1 checkout and Luau CLI:
```sh
python /path/to/VISE/scripts/validate-luau-scripts.py --strict --check vise/rifts_camera.luau
python tests/menu_test.py /path/to/luau /path/to/VISE/scripts/lib/menu_bridge.luau
cc -std=c11 -Ivendor/include -Isrc src/seated_view.c tests/seated_test.c -lm -o seated_test
./seated_test
```

Build the cockpit checks and regenerate the browser replay from the repository root:

```sh
cc -std=c11 -Ivendor/include -Isrc src/cockpit.c src/seated_view.c tests/cockpit_test.c -lm -o /tmp/cockpit-test
/tmp/cockpit-test
cc -std=c11 -Ivendor/include -Isrc src/cockpit.c src/seated_view.c tools/cockpit_replay.c -lm -o /tmp/cockpit-replay
/tmp/cockpit-replay > Cockpit-Replay.html
```

## Dependencies

Khronos OpenXR 1.1.43 supplies the unmodified Windows x64 loader, import library, hello_xr sample and headers. The license is in vendor/share/doc/openxr/LICENSE. This project requests OpenXR 1.0. VISE supplies the menu bridge on the target PC.

- https://github.com/KhronosGroup/OpenXR-SDK-Source/releases/tag/release-1.1.43
- https://github.com/letilav0/VISE/tree/v0.3.1
