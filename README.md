<h1 align="center">LarpCity Rift S VR</h1>

<p align="center"><strong>An experimental seated VR camera for offline free roam in Grand Theft Auto VI.</strong><br>
Built around one driving test: reverse the car, look over your shoulder, and keep steering independently.</p>

<p align="center"><a href="#quick-start">Quick start</a> · <a href="#controls">Controls</a> · <a href="#rift-s-and-vise">Rift S and VISE</a> · <a href="#development">Development</a> · <a href="#distribution-and-rights">Distribution and rights</a></p>

> [!IMPORTANT]
> **v0.5.0 checks whether the LarpCity runner can render the game in stereo. It cannot yet.** LarpCity v1.2.4 has no interface for setting a per-eye camera or for rendering one simulation tick twice; see [Runner findings](#runner-findings-v050). The standalone OpenXR cockpit and the desktop practice yard from v0.4.0 are unchanged. The project targets offline free roam only. Story missions and online play are outside its scope.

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
| Windows x64 headset probe | Reports the active OpenXR runtime, headset name and recommended eye texture sizes | Builds with MSVC 2026 on the target PC. There the Meta Horizon runtime returned `-51` (runtime unavailable) because the headset software was not running. Physical Rift S test pending |
| Standalone VR cockpit | Draws a parked wireframe cockpit using D3D11 and two OpenXR eye swapchains | Builds with MSVC 2026 on the target PC. Frame submission passes against a simulated runtime there. Physical headset test pending |
| Runner interface probe | A read-only Rust tool that reports the runner build, graphics backend, extension points and stereo markers | Run against LarpCity v1.2.4 on the target PC |
| VISE camera sampler | Reads game camera position, rotation and field of view on demand | Validated against VISE v0.3.1 and game profile 1.0.2.1. Not installed on the target PC yet, so the live runner test is still pending |
| In-game VR | Planned first scene is the view from a parked car | Blocked: the runner exposes no stereo render path (see below) |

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

## Runner findings (v0.5.0)

Checked on the target PC on 9 December 2026 against **LarpCity v1.2.4 Windows NVIDIA**, built from commit `00af3db`. The `larp.exe` SHA-256 matched `BUILD.txt`. No runner source is installed locally. The runner is published under GPL-3.0 at `github.com/larpcity/larp`. Evidence comes from the installed files, PE export tables, strings in `larp.exe` and `logs/play.log`. To reproduce it, run the probe below.

| Question | Answer for this build | Evidence |
| --- | --- | --- |
| What runs the game? | `larp.exe`, a Rust runner that runs the Xbox Series build natively on Windows with high-level emulation of system calls | Crate names in the log and strings: `larp_hle`, `larp_gpu`, `larp_loader`. The log reports the console profile `Xbox Series X` |
| Graphics backend | **Direct3D 12**, not D3D11 | `larp.exe` exports only `D3D12SDKPath` and `D3D12SDKVersion`. The Agility SDK is in `bin/D3D12/`. The log reports `larp_gpu::host: swap chain: presenting to a window`, plus DLSS and FSR on DX12 |
| Who renders the scene? | The game's own renderer. Its GPU commands and shaders are translated to D3D12 by `larp_gpu` | Log lines for shader translation, `shader-replace` and the DXIL validator |
| Who owns the render targets? | `larp_gpu`. It owns the host swap chain and the translated title resources, and copies the HUD-less colour for frame generation | `larp_gpu::host` (swap chain) and `larp_gpu::hudless` in the log |
| Where are camera pose and projection set? | Inside the game's code. The runner only **reads** the game's "viewport record" (matrix, near, far, FOV) to feed DLSS and MVFG frame generation | Strings `crates\larp-gpu\src\dlssfg.rs`, `slfg.rs`, `DLSSG.CameraViewToClip` and `no hook for this build (the title's viewport records)`. Nothing is exported |
| Camera hooks that do exist | Mouse 1:1 camera input, auto-centre in vehicles and the first-person selector. All three change gameplay input or camera mode, not the render projection | `larp_hle::mousehook`, `larp_hle::vehicle` and the `camera selector` strings |
| Native mod interface | `mods/*.dll` are loaded and get only `DllMain`. `larp.exe` exports no API to them | `larp::mods: mod loaded`. `worldsmith.dll` exports only `DllMain` and `ws_notice` |
| VISE 0.3.1 interface | Plugins export `vise_plugin_init`. `vise-menu.asi` adds menu registration and `vise-luau.asi` adds Luau and UI dispatch. Game natives can be called from Luau | Export tables. None of them sets a per-eye projection or renders the scene twice |
| Frame capture | `LARP_CAPTURE`, `LARP_CAPTURE_FRAMES` and `LARP_CAPTURE_WORLD` save PNGs of single frames | Strings in `larp.exe`. Not yet exercised |
| Stereo or VR path | **None.** No `openxr`, `openvr`, multiview, view-instancing or eye strings. The only `stereo` hit is the Opus audio decoder's `silk\stereo.rs` | Probe string scan |

**What is missing.** Both of these must happen inside the runner (`larp_gpu`/`larp_hle`) or the game renderer, and this build exposes neither:
1. A hook that replaces the view and projection of the game's main scene camera before it records its frame.
2. A way to record and render that frame twice, once per eye, for the same simulation tick.

A UI callback (VISE menu), a readable camera (VISE sampler, viewport record) and the final desktop image (swap chain) each prove only that one capability.

**Candidate routes, in order of effort:**
- *Depth-based reprojection inside a runner fork.* `larp_gpu` already has, for each frame, the depth, motion vectors, HUD-less colour and the camera matrices it gives DLSS frame generation. A fork could synthesise the second eye from those. Both eyes would come from one simulation instant, but parallax near a windscreen pillar would show disocclusion gaps. This is not genuine stereo, though it is the smallest step that could reach a headset.
- *Alternate-eye rendering.* Offset the camera on even and odd frames. The two eyes then come from different simulation ticks, which fails the same-instant requirement while driving.
- *True dual rendering.* Re-record the game's scene pass with a second view. This needs deep knowledge of the game renderer's command stream, and it is the only route that gives genuine stereo.

### Runner source map (`larpcity/larp` at `00af3db`)

The source was cloned beside this repository, not into it, and checked at the exact commit of the installed build. Paths are relative to the runner repository. RVAs and offsets apply only to the game executable that `larp-game` lists for build 1.0.2.1.

| Role | File and symbol | What it does |
| --- | --- | --- |
| Camera record layout | `crates/larp-game/src/hooks.rs`, `struct Viewports` and its 1.0.2.1 entry (`viewports: Some(Viewports { … })`) | `g_frame_viewports_q` sits at image `+0xA94_BBB0`. There are 16 records of `0x730` bytes. The record index is at `+0xA21_0D10` or `+0xA21_0D14`, picked by the thread flags (TLS `+0x12D8`, mask `0x26`). The camera matrix (rows right, up, back, position) is at record `+0xC0`. Near, far, vertical FOV in degrees and aspect are at `+0x6D0` |
| Camera reader | `apps/larp/src/hooks.rs`, `fn camera()` and `fn camera_source()` | Reads the record on the thread that records the upscaler dispatch and passes it to `larp_hle::dlssfg::set_camera_source`. It is read-only |
| Camera consumer | `crates/larp-gpu/src/dlssfg.rs`, `pub struct Camera`, `set_camera_source` and `fn dispatched` | Copies the game's depth and motion vectors at its upscaler dispatch, then pairs them with the camera for frame generation. This is the existing per-frame point where depth, motion vectors and camera are all known: the reprojection route's input |
| Per-thread viewports | `crates/larp-game/src/subrender.rs`, `SlotViewports` (create `0x580_45B0`, refresh `0x249_3310`, size `0x730`), and `apps/larp/src/subrender.rs`, `fn viewports_refresh` | The game's own function that refreshes the render threads' viewports. The runner already detours it, calls the original, then copies whole viewports. It is the same size as a camera record, which suggests the same viewport struct; that is not yet proven. **This is the leading eye-offset hook candidate**: after the original returns, shift the camera position along its right row |
| Simulation frame ID | `crates/larp-game/src/hooks.rs`, `WatchedRings.live_counter` and `snapshot_counter` (`g_frame_game_tick_count` at `+0xABC_E29C`, render snapshot pointer at `+0xABC_E2A8`) | Game tick counters. The render-side snapshot identifies which simulation tick a frame shows: the same-instant check |
| Frame hooks | `apps/larp/src/hooks.rs`, `ingame_ticking` (`frame_game_state_ingame_tick_q`, `+0x81_2620`) and `frame_token_posting` (`frame_post_frame_token`) | Each in-game tick, and the start of each render-thread frame |
| Present | `crates/larp-gpu/src/queue.rs`, `extern "system" fn present` (the game's present call), then `crates/larp-gpu/src/host.rs`, `Host::present` | `Host::present` copies the game's presented texture (`shown`) and overlay planes into the D3D12 swap chain. An OpenXR swapchain submission would go here, beside the window copy |
| HUD-less colour | `crates/larp-gpu/src/hudless.rs`, `fn presented` | The scene colour without the interface, already copied for frame generation |
| Monitor captures | `crates/larp-gpu/src/capture.rs` (`LARP_CAPTURE=<folder>`, the F7 key or a file named `now`, `LARP_CAPTURE_FRAMES=<n>`) | Saves presented frames as half-size PNGs. This is the monitor-viewable test output for an eye-offset experiment |

### Eye-offset experiment: result (9 December 2026, target PC, game build 1.0.2.1)

**The rendered view did not move.** The run used branch `vr/eye-offset-experiment`, commit `3599727`, installed into the real runner with backups; see "Experimental install" below.

What the run showed:
- The game's slot-viewport refresh (`0x249_3310`) is **not called per frame** in game. The hook therefore moved to the render thread's frame begin (`frame_token_posting` in `apps/larp/src/hooks.rs`). That fires every frame and logs the game tick.
- It reached the two `g_frame_viewports_q` records in use and up to 10 slot viewports.
- The two records' layout was learnt from a non-identity camera: camera at `+0xC0`, view matrices at `+0x40` and `+0x140`, no composite matrix found. Their camera sat at about (0.4, −2.3, 1.8), near the world origin, while the player was out in the city. These records do not hold the live scene camera at frame begin.
- With the car parked, the offset file was switched through 0, +0.25, −0.25, +0.032, −0.032 and back to 0 while the game ran. The log confirms each change at a known game tick.
- The +0.25 m and −0.25 m captures are geometrically identical: the car does not move against the distant billboard pole. The log's per-frame count also reports 0 viewports moved while an offset was set.
- The game stayed stable throughout.

**Conclusion.** Neither `g_frame_viewports_q` nor the slot viewports is the camera the scene pass reads, at least at render-frame begin with frame generation off. The record that `dlssfg` reads describes the upscaler's view, not necessarily the scene's.

**Next step.** Find the live scene camera. The VISE camera sampler gives its world position, and a read-only external memory scan of the running `larp.exe` can then list every rigid 4×4 matrix at that position. Those are the candidate camera structs to hook instead.

### Experimental install on the target PC

At the user's request, the experiment is installed into the real runner:
- `bin\larp.exe` is replaced. The original is `bin\larp.exe.official-v1.2.4`, SHA-256 `81C9…F897`.
- `bin\launch.ps1` has three added lines that set `LARP_EYE_OFFSET_FILE`, `LARP_CAPTURE` and `LARP_FRAME_GENERATION=off`. The original is `bin\launch.ps1.official-v1.2.4`.
- The offset is read live from `vr-experiment\eye-offset.txt` (metres, 0 = off). Captures go to `vr-experiment\captures`.
- `Restore-Official-LarpCity.cmd` in the runner folder puts both originals back.

### Eye-offset experiment: design

The experiment is on branch `vr/eye-offset-experiment` of the local runner clone, commit `62b5889`. It is a local experiment that will not be proposed upstream. It adds `apps/larp/src/eyeoffset.rs` and one call in `apps/larp/src/subrender.rs`, `viewports_refresh`. With `LARP_EYE_OFFSET_M=<metres>` set, it works on the render threads' slot viewports each time the game refreshes them:
- It moves the camera at `+0xC0` along its right row.
- At the first refresh, it finds every matrix in the `0x730` struct that is the camera's inverse (a view matrix) or the camera times a perspective projection (a composite), in row or column form. It logs their offsets.
- It rewrites those matrices to match the moved camera, and logs the game tick (`g_frame_game_tick_count`).

The hook is active only while the runner's extra recording threads are on, as they are by default.

Verified on the target PC:
- The pinned Rust 1.98.1 toolchain builds the runner (`cargo build --release -p larp`, about 1 minute).
- All 70 tests of the `larp` app pass, including 3 new ones. These check the matrix detection and confirm that a moved camera keeps its view and projection consistent.

Not yet run in game.

The staging copy is separate from the installed runner, which is only read:

```powershell
cd <runner clone>; cargo build --release -p larp
.\tools\runner-staging\New-EyeOffsetStaging.ps1 -LarpExe <runner clone>\target\release\larp.exe -Staging <staging folder>
```

The script copies `bin\`, `mods\`, `data\`, the 6.8 GB `cache\`, `game-dir.txt` and `options.ini`, then puts the experimental `larp.exe` into the copy. Delete the staging folder to undo it. [`Start-EyeOffset.ps1`](tools/runner-staging/Start-EyeOffset.ps1) starts the game with frame generation off and captures in `captures\<offset>\`. [`Capture-Now.cmd`](tools/runner-staging/Capture-Now.cmd) saves the next frame by creating the runner's `now` file. A plain release build has no F7 capture key, and F7 also toggles first person.

What to look for:
- **The log reports a derived layout and the two captures differ:** a near windscreen pillar shifts against a distant landmark, by opposite amounts at `+0.032` and `-0.032`. Then one view can be steered. The next step is rendering both eyes for the same tick.
- **The log reports no layout:** the slot camera is not a rigid matrix, so the struct needs mapping by hand.
- **There is a layout but the picture does not move:** the scene camera comes from another copy, such as the `g_frame_viewports_q` record or a constant buffer, and the hook point must move there.

This experiment proves only that one view can be steered. Rendering both eyes for one tick remains the hard part.

## Development

The [cockpit camera](src/cockpit.c) takes a vehicle seat pose and two OpenXR eye poses. Each eye keeps its own position and field of view when the driver turns or recenters. The [desktop simulation](desktop/simulation.js) owns vehicle movement separately, so a glance out the side window cannot change the steering input.

| Goal | From the repository root |
| --- | --- |
| Check the driving sequence and bundled camera | `node tests/desktop_test.cjs` |
| Exercise browser controls with Playwright installed | `python tests/desktop_browser.py /path/to/chromium` |
| Rebuild the standalone desktop page with Zig 0.13.0 | `python desktop/build.py /path/to/zig` |
| Rebuild the Windows cockpit | Run `build-cockpit.cmd` in an x64 Visual Studio Developer Command Prompt with the Windows SDK |
| Rebuild the Windows probe | Run `build.cmd` in an x64 Visual Studio Developer Command Prompt |
| Build everything into `build\` and run all C, Node and Rust tests (leaves `bin\` untouched) | `test-windows.cmd` (finds Visual Studio itself) |
| Probe the installed runner for render and camera interfaces (read-only) | `cargo run --release --manifest-path tools/larp-vr-probe/Cargo.toml -- --out larp-vr-report.txt` |

The [runner probe](tools/larp-vr-probe/src/main.rs) defaults to `%LOCALAPPDATA%\CNF-Larp-Community`, or takes the runner folder (or its `bin`) as an argument. It reads files only and never starts or injects into `larp.exe`. Its report is ignored by Git because it contains machine details.

The [headset frame loop](src/headset/frame.c) obtains both eye poses for the same predicted display time, composes them with the seat anchor and submits the images as a projection layer. Frames with invalid pose flags or a runtime instruction to skip rendering end with zero layers. The [D3D11 scene](src/headset/graphics.c) and [session lifecycle](src/headset/main.c) are separate from the camera math.

Run the simulated frame-sequence regression from the repository root on a system with a C11 compiler:

```sh
cc -std=c11 -Ivendor/include src/headset/frame.c src/cockpit.c src/seated_view.c tests/headset_frame_test.c -lm -o /tmp/rift-frame-test
/tmp/rift-frame-test
```

**Roadmap.** Done in v0.5.0: the runner was checked for a stereo render interface and has none (see [Runner findings](#runner-findings-v050)). Next, confirm headset detection with the Meta Horizon software running, and sample the in-game camera with VISE. Then prototype the reprojected second eye in a GPL fork of the runner, and look for a true dual-render hook. The first in-headset acceptance test is a parked car: lean towards the dashboard, check depth against a distant landmark, and turn your head while the steering stays centred.

## Contributing

Contributions and hardware test reports are welcome. Read [CONTRIBUTING.md](CONTRIBUTING.md) and the [Code of Conduct](CODE_OF_CONDUCT.md) first.

## Distribution and rights

> [!WARNING]
> **Keep proprietary game and platform materials out of this repository.** This applies to commits, pull requests, release archives, issue attachments and download links. Do not submit game executables, extracted assets, audio, maps, decrypted packages, console firmware, keys, or instructions for bypassing access controls. Share a minimal reproduction, version numbers and relevant log lines instead.

The v0.5.0 project contains the prototype, its synthetic practice yard, diagnostic tools and the third-party OpenXR components listed below. It includes **no GTA VI game files** and does not distribute the LarpCity runner. Users are responsible for obtaining any separately required software through authorised channels and complying with its terms.

This is an independent community project. Rockstar Games, Take-Two Interactive, Meta, Khronos and the VISE maintainers have no stated affiliation with or endorsement of it. Product and trademark names identify the intended software and hardware. Their use here grants no rights to the underlying games, brands or assets.

| Third-party component | Use and attribution |
| --- | --- |
| [Khronos OpenXR 1.1.43](https://github.com/KhronosGroup/OpenXR-SDK-Source/releases/tag/release-1.1.43) | The distribution includes OpenXR headers, the Windows loader and import library, and the upstream `hello_xr` sample. Preserve the [bundled licence](vendor/share/doc/openxr/LICENSE) and notices when redistributing these components. |
| [VISE v0.3.1](https://github.com/letilav0/VISE/tree/v0.3.1) | The Luau sampler uses the menu bridge supplied by the user’s VISE installation. Refer to the upstream project for its terms. |

The project’s original code is released under the [GNU GPL v3.0](LICENSE). The bundled OpenXR licence applies to its covered components.

**Rights concerns.** To flag a specific file, identify its repository path and the material at issue. Please keep personal contact information and proprietary evidence out of public issues. Security vulnerabilities should be reported privately as described in [SECURITY.md](SECURITY.md). Rights holders seeking formal removal can use [GitHub’s DMCA takedown process](https://docs.github.com/en/site-policy/content-removal-policies/dmca-takedown-policy).
