<h1 align="center">LarpCity Rift S VR</h1>

<p align="center"><strong>An experimental seated VR camera for offline free roam in Grand Theft Auto VI.</strong><br>
Built around one driving test: reverse the car, look over your shoulder, and keep steering independently.</p>

<p align="center"><a href="#quick-start">Quick start</a> · <a href="#controls">Controls</a> · <a href="#rift-s-and-vise">Rift S and VISE</a> · <a href="#development">Development</a> · <a href="#distribution-and-rights">Distribution and rights</a></p>

> [!IMPORTANT]
> **v0.4.0 adds a standalone Windows OpenXR cockpit for the Rift S.** You can walk, drive and preview stereo in a standalone practice yard. Rendering the game world into the Rift S is the next integration milestone. The project targets offline free roam only. Story missions and online play are outside its scope.

## Quick start

1. Download the repository using **Code → Download ZIP** and extract it, or clone it locally.
2. Open **[Free-Roam.html](Free-Roam.html)** from the extracted folder in a desktop browser. The prototype runs offline and includes its camera code. You can leave the headset unplugged.
3. Walk forward to the orange car’s driver-side door and press **E**. Reverse with **S**, drag to look over your shoulder, then brake with **Space**. Once stopped, press **E** to step out beside the car.

For a closer look at the camera geometry, open **[Cockpit-Replay.html](Cockpit-Replay.html)** locally. Switch between *Neutral* and *Lean left* and compare the dashboard pillar against the distant sign in each eye.

## Controls

| Action | On foot | In the driver’s seat |
| --- | --- | --- |
| **W / S** | Walk forward / backward | Accelerate / slow down, then reverse |
| **A / D** | Step left / right | Steer left / right |
| **Drag or arrow keys** | Look around | Look independently of steering |
| **J / L** | — | Lean left / right |
| **E** | Enter near the driver’s door | Exit once stopped |
| **Space** | — | Brake |
| **R** | Level the view | Recenter head-look and lean |
| **Stereo** | Toggle side-by-side views | Toggle side-by-side views |

## Standalone VR cockpit

With the Rift S ready in your PC VR software, extract the complete project and run **[Run-VR-Cockpit.cmd](Run-VR-Cockpit.cmd)** from a writable folder. The application uses the active OpenXR runtime. Keep its console focused for keyboard controls. Sit facing forward at startup. Press **R** to reset the seat centre or **Q** to exit.

Look through the orange windscreen outline at the blue road markers. Lean sideways: the wheel should shift against the distant marker, with the scene staying fixed as you turn your head. The first accepted projection layer prints a confirmation in the console. If runtime startup fails, the console stays open with the failing operation or stage. The cockpit is a stationary synthetic scene; the interactive drive remains available in the desktop page.

## Rift S and VISE

| Component | What it does today | Verification |
| --- | --- | --- |
| Desktop free roam | Uses the C cockpit camera, compiled to WebAssembly, to calculate both eye views | Walk, enter, reverse, look, stop and exit tested in Chromium |
| Windows x64 headset probe | Reports the active OpenXR runtime, headset name and recommended eye texture sizes | Cross-compiled. Physical Rift S test pending |
| Standalone VR cockpit | Draws a parked wireframe cockpit using D3D11 and two OpenXR eye swapchains | Windows x64 build checked. Frame submission tested with a simulated runtime. Physical headset test pending |
| VISE camera sampler | Reads game camera position, rotation and field of view on demand | Validated against VISE v0.3.1 and game profile 1.0.2.1. Live runner test pending |
| In-game VR | Planned first scene is the view from a parked car | Requires a verified way to render both eyes at the same simulation time |

<details>
<summary><strong>Run the Windows headset checks</strong></summary>

1. Connect the Rift S and confirm the Meta/Oculus PC software reports it ready.
2. Run [Check-Rift-S.cmd](Check-Rift-S.cmd) from the extracted folder. It writes `rift-report.txt` beside the script. If your runner uses a custom location, drag its `bin` folder onto the script.
3. Run [Try-Stereo-Cubes.cmd](Try-Stereo-Cubes.cmd) for a standalone tracked scene using Khronos’s `hello_xr` sample. Close the sample before launching another VR application.

</details>

<details>
<summary><strong>Install or remove the VISE camera sampler</strong></summary>

The sampler targets **VISE v0.3.1** with **game profile 1.0.2.1**. It expects the existing VISE helper at `scripts/lib/menu_bridge.luau`.

1. Copy [rifts_camera.luau](vise/rifts_camera.luau) into the `scripts` folder beside your runner’s `larp.exe`. The default project layout uses `%LOCALAPPDATA%\CNF-Larp-Community\bin\scripts\`.
2. In free roam, select **Extensions & Custom Menus → Rift S VR 0.1 → Sample game camera**. Turn the game camera and select it again. The sampler retains its original **0.1** menu label.
3. Compare the two yaw readings. Full samples appear in `vise.log` beside the runner. To uninstall, remove `rifts_camera.luau` and restart the runner.

</details>

## Development

The [cockpit camera](src/cockpit.c) takes a vehicle seat pose and two OpenXR eye poses. Each eye keeps its own position and field of view when the driver turns or recenters. The [desktop simulation](desktop/simulation.js) owns vehicle movement separately, so a glance out the side window cannot change the steering input.

| Goal | From the repository root |
| --- | --- |
| Check the driving sequence and bundled camera | `node tests/desktop_test.cjs` |
| Exercise browser controls with Playwright installed | `python tests/desktop_browser.py /path/to/chromium` |
| Rebuild the standalone desktop page with Zig 0.13.0 | `python desktop/build.py /path/to/zig` |
| Rebuild the Windows cockpit | Run `build-cockpit.cmd` in an x64 Visual Studio Developer Command Prompt with the Windows SDK |
| Rebuild the Windows probe | Run `build.cmd` in an x64 Visual Studio Developer Command Prompt |

The [headset frame loop](src/headset/frame.c) obtains both eye poses for the same predicted display time, composes them with the seat anchor and submits the images as a projection layer. Frames with invalid pose flags or a runtime instruction to skip rendering end with zero layers. The [D3D11 scene](src/headset/graphics.c) and [session lifecycle](src/headset/main.c) are separate from the camera math.

Run the simulated frame-sequence regression from the repository root on a system with a C11 compiler:

```sh
cc -std=c11 -Ivendor/include src/headset/frame.c src/cockpit.c src/seated_view.c tests/headset_frame_test.c -lm -o /tmp/rift-frame-test
/tmp/rift-frame-test
```

**Roadmap.** First, confirm headset detection and in-game camera sampling on the target PC. Then verify that the runner can supply independent left- and right-eye images for one simulation frame. The first in-headset acceptance test is a parked car: lean towards the dashboard, check depth against a distant landmark, and turn your head while the steering stays centred.

## Contributing

Contributions and hardware test reports are welcome. Read [CONTRIBUTING.md](CONTRIBUTING.md) and the [Code of Conduct](CODE_OF_CONDUCT.md) first.

## Distribution and rights

> [!WARNING]
> **Keep proprietary game and platform materials out of this repository.** This applies to commits, pull requests, release archives, issue attachments and download links. Do not submit game executables, extracted assets, audio, maps, decrypted packages, console firmware, keys, or instructions for bypassing access controls. Share a minimal reproduction, version numbers and relevant log lines instead.

The v0.4.0 project contains the prototype, its synthetic practice yard, diagnostic tools and the third-party OpenXR components listed below. It includes **no GTA VI game files** and does not distribute the LarpCity runner. Users are responsible for obtaining any separately required software through authorised channels and complying with its terms.

This is an independent community project. Rockstar Games, Take-Two Interactive, Meta, Khronos and the VISE maintainers have no stated affiliation with or endorsement of it. Product and trademark names identify the intended software and hardware. Their use here grants no rights to the underlying games, brands or assets.

| Third-party component | Use and attribution |
| --- | --- |
| [Khronos OpenXR 1.1.43](https://github.com/KhronosGroup/OpenXR-SDK-Source/releases/tag/release-1.1.43) | The distribution includes OpenXR headers, the Windows loader and import library, and the upstream `hello_xr` sample. Preserve the [bundled licence](vendor/share/doc/openxr/LICENSE) and notices when redistributing these components. |
| [VISE v0.3.1](https://github.com/letilav0/VISE/tree/v0.3.1) | The Luau sampler uses the menu bridge supplied by the user’s VISE installation. Refer to the upstream project for its terms. |

The project’s original code is released under the [GNU GPL v3.0](LICENSE). The bundled OpenXR licence applies to its covered components.

**Rights concerns.** To flag a specific file, identify its repository path and the material at issue. Please keep personal contact information and proprietary evidence out of public issues. Security vulnerabilities should be reported privately as described in [SECURITY.md](SECURITY.md). Rights holders seeking formal removal can use [GitHub’s DMCA takedown process](https://docs.github.com/en/site-policy/content-removal-policies/dmca-takedown-policy).
