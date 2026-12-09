# LarpCity Rift S VR · 0.1

Offline free roam on Windows x64, targeting Daniel’s Oculus Rift S and LarpCity community runner. Story missions are outside scope. This checkpoint contains a headset probe, a standalone stereo sample, a VISE camera reader and reusable seated recenter math. The game and headset are still independent.

## First run on Windows

1. Extract the whole archive to a writable folder. Connect the Rift S and confirm the Meta/Oculus PC software shows it as ready. Close other VR apps. Double-click **Check-Rift-S.cmd**. It uses the active OpenXR runtime, prints the runtime-reported headset name and both recommended eye texture sizes, and writes **rift-report.txt** alongside the script. It also looks for the earlier runner layout. For a custom folder, drag the runner's bin folder onto the script. A missing runner entry is independent of the headset result. No compiler or Python installation is needed.
2. If the runtime connection fails, check the active OpenXR runtime setting in your PC VR software. If the runtime connects but headset detection fails, check the Rift S USB and DisplayPort status. The probe creates no session, so it does not show a scene.
3. Optional visual test: start **Try-Stereo-Cubes.cmd**, put on the headset and lean sideways. The bundled Khronos hello_xr sample should show a tracked test scene. Close the sample before starting the game. The sample additionally imports the Vulkan loader and Microsoft Visual C++ x64 runtime even in D3D11 mode. If Windows reports a missing DLL, record its name. The probe can be run independently.
4. Camera check: the script targets VISE v0.3.1 / game profile 1.0.2.1. Confirm your versions before using it. Copy **vise/rifts_camera.luau** into **%LOCALAPPDATA%\CNF-Larp-Community\bin\scripts\** (or scripts beside your larp.exe). The existing scripts/lib/menu_bridge.luau must be present. Open free roam and select **Extensions & Custom Menus → Rift S VR 0.1 → Sample game camera**. Turn the game camera and select again. The counter and yaw should change. The runner’s vise.log also records position, rotation and FOV. Remove this single script and restart to uninstall. No function keys are assigned.

## Development handoff

The archive contains a Git working tree on main, tagged v0.1.0. Keep future changes in this project. The headset probe is src/probe.c. Rebuild with build.cmd in an x64 Visual Studio Developer Command Prompt. src/seated_view.c converts each eye from OpenXR reference space into a recentered seated space, retaining eye separation and height changes. Call it only with valid tracked poses and normalized quaternions. Its axes are still OpenXR axes. The game-space scale, axes, cockpit anchor and camera ownership need on-device validation.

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

## Dependencies

Khronos OpenXR 1.1.43 supplies the unmodified Windows x64 loader, import library, hello_xr sample and headers. The license is in vendor/share/doc/openxr/LICENSE. This project requests OpenXR 1.0. VISE supplies the menu bridge on the target PC.

- https://github.com/KhronosGroup/OpenXR-SDK-Source/releases/tag/release-1.1.43
- https://github.com/letilav0/VISE/tree/v0.3.1
