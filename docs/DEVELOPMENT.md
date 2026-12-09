# Development guide

How the code fits together, and how to build and test it. For *what* to work on next, see [ROADMAP.md](ROADMAP.md).

## How it fits together

```
 Head pose (OpenXR)          Car seat pose
        │                         │
        └──────► src/cockpit.c ◄──┘     ← shared camera maths (C11)
                 src/seated_view.c
                       │
       ┌───────────────┼──────────────────────┐
       ▼               ▼                      ▼
 desktop/  (→ WASM)  src/headset/ (OpenXR+D3D11)  [future] runner fork (Rust, D3D12)
 Play/Free-Roam.html bin/rift-cockpit.exe         the real game in the headset
```

- **[cockpit.c](../src/cockpit.c)** takes a vehicle seat pose and two OpenXR eye poses. Each eye keeps its own position and field of view when the driver turns or recenters.
- **[desktop/simulation.js](../desktop/simulation.js)** owns vehicle movement separately, so a glance out the side window can never change the steering.
- **[src/headset/frame.c](../src/headset/frame.c)** gets both eye poses for the same predicted display time, combines them with the seat anchor, and submits a projection layer. Frames with invalid poses, or that the runtime says to skip, end with zero layers. The [D3D11 scene](../src/headset/graphics.c) and [session lifecycle](../src/headset/main.c) are kept separate from the maths.
- **[runner/probe](../runner/probe/src/main.rs)** is a read-only Rust tool that inspects an installed LarpCity runner. It never starts or injects into `larp.exe`.

## Folder map

| Folder | Contents |
| --- | --- |
| `Play/` | Things users double-click: browser demos and headset launchers |
| `bin/` | Prebuilt Windows executables + OpenXR loader (used by `Play/`) |
| `src/` | C sources: camera maths, headset app (`headset/`), OpenXR probe |
| `desktop/` | Browser demo sources; `build.py` bundles them into `Play/Free-Roam.html`. `cockpit_replay.c` generates `Play/Cockpit-Replay.html` |
| `vise/` | In-game Luau camera sampler for VISE |
| `runner/probe/` | Rust tool that inspects the LarpCity runner |
| `runner/camscan/` | Read-only scanner that finds the live scene camera in a running `larp.exe` |
| `runner/patches/` | Experimental patches for the LarpCity runner source |
| `runner/staging/` | Scripts to run a patched runner from a safe copy |
| `scripts/` | Windows build and test scripts |
| `tests/` | C, Node, Python and Luau tests |
| `vendor/` | Khronos OpenXR headers, loader and licence |
| `docs/` | Roadmap, this guide, and research notes |

## Build and test

All commands run from the repository root.

| Goal | Command |
| --- | --- |
| **Build everything and run all tests (Windows)** | `scripts\test-windows.cmd` (finds Visual Studio itself; outputs to `build\`, leaves `bin\` alone) |
| Driving sequence + bundled camera test | `node tests/desktop_test.cjs` |
| Browser control test (needs Playwright) | `python tests/desktop_browser.py <path to chromium>` |
| VISE menu test | `python tests/menu_test.py <path to luau> <path to VISE menu_bridge.luau>` |
| Rebuild `Play/Free-Roam.html` (Zig 0.13.0) | `python desktop/build.py <path to zig>` |
| Rebuild `bin\rift-cockpit.exe` | `scripts\build-cockpit.cmd` in an x64 VS Developer Command Prompt |
| Rebuild `bin\rift-probe.exe` | `scripts\build-probe.cmd` in an x64 VS Developer Command Prompt |
| Probe the installed runner (read-only) | `cargo run --release --manifest-path runner/probe/Cargo.toml -- --out larp-vr-report.txt` |
| Build the camera scanner | `cargo build --release --manifest-path runner/camscan/Cargo.toml`, then see [its README](../runner/camscan/README.md) |

The runner probe defaults to `%LOCALAPPDATA%\CNF-Larp-Community`, or takes the runner folder as an argument. Its report is git-ignored because it contains machine details.

Headset frame-loop test on any system with a C11 compiler:

```sh
cc -std=c11 -Ivendor/include src/headset/frame.c src/cockpit.c src/seated_view.c tests/headset_frame_test.c -lm -o build/rift-frame-test
build/rift-frame-test
```

## Working on the runner

The LarpCity runner ([larpcity/larp](https://github.com/larpcity/larp), GPL-3.0) is a separate repository. Clone it **beside** this one, not inside it. See [runner/patches/README.md](../runner/patches/README.md) for applying the experiment patches and [research/runner-findings.md](research/runner-findings.md) for the source map and results.
