<h1 align="center">LarpCity Rift S VR</h1>

<p align="center"><strong>Work in progress: adding Oculus Rift S VR support to LarpCity (offline free roam).</strong><br>
First target: sit in a parked car, look around in real 3D, and keep steering independently of your head.</p>

<p align="center"><a href="#what-you-can-try-today">Try it</a> · <a href="#install">Install</a> · <a href="#controls">Controls</a> · <a href="docs/ROADMAP.md">Roadmap</a> · <a href="docs/DEVELOPMENT.md">Develop</a></p>

> [!IMPORTANT]
> **Can I play LarpCity in VR yet? Not yet.** The VR side (headset, tracking, stereo camera) is built. The game side is not: LarpCity's runner has no VR support, and we're still finding the right camera to patch. See the **[Roadmap](docs/ROADMAP.md)** for progress and what's next.

## Progress

| | Step | Status |
| --- | --- | --- |
| ✅ | Stereo cockpit camera maths + browser demo | Done |
| ✅ | Standalone VR cockpit app (OpenXR) | Built, passes simulated tests |
| ✅ | Confirm it on a real Rift S | Tracking and stereo depth confirmed (9 Dec 2026) |
| ✅ | Read the game's camera (VISE sampler) | Position, rotation and FOV sampled in free roam |
| 🔴 | Find and move the game's real scene camera | **Current blocker** |
| ⬜ | Game image in the headset → real stereo → comfort → one-click install | Planned |

## What you can try today

| | What | Needs a headset? |
| --- | --- | --- |
| 1 | **Browser demo:** walk to a car, drive, look over your shoulder | No |
| 2 | **Headset check:** confirm your Rift S works with OpenXR | Yes |
| 3 | **VR cockpit:** sit in a simple wireframe car in VR | Yes |

None of these touch your game or LarpCity install.

## Install

### Requirements
- Windows 10/11 (64-bit)
- For VR: an **Oculus Rift S** and the **Meta Quest Link / Oculus PC app**
- For the browser demo: any modern browser (Chrome, Edge, Firefox)

### Step 1: Download
1. On GitHub, click the green **Code** button, then **Download ZIP**.
2. Right-click the ZIP, choose **Extract All…**, and pick a normal folder (e.g. `Documents\LARPCity-VR`). Don't run it from inside the ZIP.
3. Open the extracted folder, then the **`Play`** folder. Everything you need is in there.

### Step 2a: Browser demo (no headset)
1. Double-click **`Play/Free-Roam.html`**. It opens in your browser and works offline.
2. Walk (**W**) to the orange car's driver door and press **E** to get in.
3. Reverse with **S**, drag the mouse to look over your shoulder, brake with **Space**, then **E** to get out.

Also try **`Play/Cockpit-Replay.html`**: it shows the left and right eye images side by side for different head positions.

### Step 2b: Set up the Rift S (one time)
1. Plug in the Rift S and open the **Meta Quest Link** (Oculus) app. Wait until it shows the headset as connected.
2. In that app go to **Settings → General → OpenXR Runtime** and click **Set Oculus as active**.
3. Put the headset on once so it wakes up.

### Step 3: Check the headset
Double-click **`Play/Check-Rift-S.cmd`**. A window lists your headset and saves `rift-report.txt` in the `Play` folder.
Double-click **`Play/Try-Stereo-Cubes.cmd`** for a quick test scene of floating cubes. Close it before starting anything else in VR.

### Step 4: VR cockpit
Sit facing forward and double-click **`Play/Run-VR-Cockpit.cmd`**. Keep the black console window focused for the keyboard.
- Look through the orange windscreen at the blue road markers.
- Find the small orange cross just up and right of centre, lined up with the top of the far blue post. Lean sideways: the cross should split away from the post (that's depth working).
- **R** recenters your seat, **S** saves the left-eye picture as `cockpit-left-eye.bmp`, **Q** quits. The console prints frames drawn and your eye position once a second.

> [!TIP]
> **Something wrong?** If the console says the runtime is unavailable (`-51`), the Oculus app isn't running or isn't the active OpenXR runtime (see Step 2b). If Windows SmartScreen blocks a `.cmd` file, click **More info → Run anyway**. Still stuck? Open a [bug report](https://github.com/Daniel-191/LARPCity-VR/issues/new/choose).

<details>
<summary><strong>Advanced: in-game camera sampler (VISE)</strong></summary>

For testers who already run LarpCity with **VISE v0.3.1** (game profile 1.0.2.1).

1. Copy [`vise/rifts_camera.luau`](vise/rifts_camera.luau) into the `scripts` folder next to your runner's `larp.exe`, usually `%LOCALAPPDATA%\CNF-Larp-Community\bin\scripts\`.
2. Park in free roam. Press **F4** or **Insert** and open **Extensions & Custom Menus → Rift S VR 0.2 → Sample game camera**. The **Turn camera 90 deg, then sample** and **Tilt camera down, then sample** actions move the gameplay camera before taking a reading.
3. Results appear in `vise.log` next to `larp.exe`. To uninstall, delete `rifts_camera.luau` and restart.

</details>

## Controls

**Browser demo**

| Key | On foot | In the driver's seat |
| --- | --- | --- |
| **W / S** | Walk forward / back | Accelerate / brake, then reverse |
| **A / D** | Step left / right | Steer left / right |
| **Mouse drag** or **arrows** | Look around | Look around (steering not affected) |
| **J / L** | — | Lean left / right |
| **E** | Get in (near driver's door) | Get out (when stopped) |
| **Space** | — | Brake |
| **R** | Level the view | Recenter |
| **Stereo** button | Show left/right eye views | Show left/right eye views |

**VR cockpit:** **R** recenter, **Q** quit.

## What's in this folder

| Folder | What it is |
| --- | --- |
| **`Play/`** | **Start here.** Demos and headset launchers |
| `docs/` | [Roadmap](docs/ROADMAP.md), [development guide](docs/DEVELOPMENT.md), [runner research](docs/research/runner-findings.md) |
| `bin/` | Prebuilt programs used by `Play/` |
| `src/`, `desktop/`, `vise/` | Source code: camera maths + VR app, browser demo, in-game sampler |
| `runner/` | Tools and experimental patches for the LarpCity runner |
| `scripts/`, `tests/`, `vendor/` | Build scripts, tests, OpenXR SDK files |

## Contributing

Hardware test reports are the most useful thing right now. Use the *Hardware test report* issue form. For code, read [CONTRIBUTING.md](CONTRIBUTING.md) and the [development guide](docs/DEVELOPMENT.md).

## Legal

> [!WARNING]
> **Never commit or share game or platform files here**: no executables, extracted assets, audio, maps, keys, firmware, or bypass instructions. Share version numbers and log lines instead.

This repository contains **no GTA VI game files** and does not distribute the LarpCity runner. It's an independent community project with no affiliation with or endorsement from Rockstar Games, Take-Two Interactive, Meta, Khronos or the VISE maintainers. Product names only identify the software and hardware involved.

- Our code: [GNU GPL v3.0](LICENSE).
- [Khronos OpenXR 1.1.43](https://github.com/KhronosGroup/OpenXR-SDK-Source/releases/tag/release-1.1.43): headers, Windows loader and the `hello_xr` sample, under their [bundled licence](vendor/share/doc/openxr/LICENSE).
- [VISE v0.3.1](https://github.com/letilav0/VISE/tree/v0.3.1): the sampler uses the menu bridge from your own VISE install.

Rights concerns: open an issue naming the file path (no personal details or proprietary evidence), or use [GitHub's DMCA process](https://docs.github.com/en/site-policy/content-removal-policies/dmca-takedown-policy). Security issues: see [SECURITY.md](SECURITY.md).
