# Handoff prompt: Phase 4 (game picture in the Rift S)

Copy everything below the line into a new conversation.

---

You're continuing the LARPCity-VR project: Rift S VR for LarpCity, a Rust runner (`larp.exe`) that runs the GTA VI Xbox build 1.0.2.1 natively on Windows with D3D12. The user is not a programmer and wants you to do the work, including installing and testing. They get frustrated by repeated game restarts, so **design everything so one runner install covers many tests**: read settings live from files instead of rebuilding.

## Where things are

- **Project repo:** `D:\Github\LARPCity-VR` (branch `main`; commit and push tested work, which the user has approved).
  - Read first: `docs/ROADMAP.md` (Phase 4 is next) and `docs/research/runner-findings.md`, especially the sections "GPU camera finder" and "GPU eye shift: result".
  - `src/headset/` is a working C OpenXR/D3D11 cockpit test app. It has the predicted-display-time and skip-invalid-pose logic to port.
  - `runner/patches/0001`–`0009` are our runner changes as `git am` patches.
- **Runner source clone:** `D:\Github\larp-runner-src` (GPL, upstream `larpcity/larp` at `00af3db` = LarpCity v1.2.4). Our work is on local branch `vr/camera-writer-offset` at `aae7918` (not pushed anywhere; patches are the record). Start Phase 4 on a new branch from there.
  - Build: pinned Rust 1.98.1, `cargo build --release -p larp` (about 1 minute). Tests: `cargo test --release -p larp-gpu -p larp` (expect 72 + 378 passing). `cl` comes from vcvars (found via vswhere) if a build needs it.
  - Key files: `crates/larp-gpu/src/camfind.rs` (camera finder + live GPU eye shift), `crates/larp-gpu/src/draw.rs` (`camfind_tables`, called per draw/dispatch), `apps/larp/src/hooks.rs` (`camera_writer` detour at title+0x97DB60, feeds the camera), `apps/larp/src/eyeoffset.rs`, `crates/larp-gpu/src/host.rs` (`present`, `read_into`), `crates/larp-gpu/src/capture.rs` (frame captures).
- **Installed game runner:** `%LOCALAPPDATA%\CNF-Larp-Community\bin`.
  - `larp.exe` is currently our experimental build (`aae7918`).
  - The official backups are `larp.exe.official-v1.2.4` and `launch.ps1.official-v1.2.4`. `Restore-Official-LarpCity.cmd` in the runner root undoes everything.
  - Our `launch.ps1` sets these variables, all pointing into `%LOCALAPPDATA%\CNF-Larp-Community\vr-experiment\`:
    - `LARP_EYE_OFFSET_FILE` (old CPU experiment; leave at 0)
    - `LARP_CAPTURE` (captures; create a file `now` in the folder to save a PNG)
    - `LARP_FRAME_GENERATION=off`
    - `LARP_CAMFIND`
    - `LARP_EYE_GPU_FILE` = `gpu-eye.txt`
  - **Install only while the game is closed.** Ask the user to quit, copy the exe, keep a named copy, and update the memory note on install state.
- The game runs **elevated**. You can't read its memory or run elevated commands from your shell (the auto-mode classifier denies elevation). Work through the runner's own logs (`%LOCALAPPDATA%\CNF-Larp-Community\logs\play.log.err`, lines tagged `VR EXPERIMENT`) and through files it reads or writes.

## What's proven (Phase 3, done)

- The game renders **camera-relative** from a 480-byte **per-view block** that world shaders read through their view tables (`descriptor::view` gives `View::Constant(address, size)`). There are no root constant views on these passes.
- Block layout (row vectors, `v·M`):

  | Offset | Contents |
  | --- | --- |
  | `+0x000` | view rotation, translation `(0,0,0,1)` |
  | `+0x040` | projection: reverse-Z, infinite far, near 0.05, x scale 1.3125, y 2.333 |
  | `+0x080` | camera rotation |
  | `+0x0C0` | minus the camera position |
  | `+0x0D0` | position relative to a tile origin |
  | `+0x0E0` / `+0x120` | view and projection with a residual |
  | `+0x160` / `+0x1A0` | view-projection |

- Writing `<metres> m` to `gpu-eye.txt` shifts the eye live. `camfind::eye_view` patches the view and view-projection translation rows in title memory before the runner copies them.
- Measured result: ±0.25 m moved a van about 8 m away by ∓37 px, with far buildings still. ±0.032 m moved it ∓4 px. The HUD was unaffected and the game stayed stable. `p` mode (position vectors) does nothing.
- Untested: passes that don't use this block (shadows, reflections, screen-space effects) may look wrong in one eye.

## Phase 4 goal (from the roadmap)

Get the game picture into the Rift S, at first mono on a floating screen, then with head look:
1. In the runner, start an OpenXR session on the game's D3D12 device (`XR_KHR_D3D12_enable`; the Oculus runtime supports it).
2. At `Host::present` (`crates/larp-gpu/src/host.rs`), copy the frame into an OpenXR swapchain beside the normal window output.
3. Show it as a large quad layer first. That's comfortable and needs no camera changes.
4. Then feed the headset's rotation into the per-view block. Rotate the view and camera rotation and recompute the view-projections, the same way `eye_view` applies the shift, so looking around turns the in-game view. Keep it switchable from a live file.
5. Port `src/headset/frame.c`'s pacing: one predicted display time for both eyes, and skip frames with invalid poses.

**Done when:** the game shows in the headset and head look turns the in-game view.

## How to work with this user

- Make **everything toggleable from files read live** (mode on/off, quad size and distance, head-look on/off, yaw/pitch scale), so one install covers a whole test session. Bundle several features into one build to minimise restarts, and tell the user up front how many restarts to expect.
- Keep the OpenXR path fail-safe: if there's no headset or runtime, or session creation fails, log it and run the game normally.
- Test on your side first (unit tests for the maths, a fixture or headless check where you can), then install and drive the in-game test yourself: captures, log reading, file toggles. Ask the user only for what needs them, such as quitting or starting the game, parking, putting on the headset, or saying what they see.
- After each verified step: export the runner commits as numbered patches into `LARPCity-VR/runner/patches/` (next is `0010`), update `runner/patches/README.md`, `docs/ROADMAP.md` and `docs/research/runner-findings.md`, then commit and push LARPCity-VR.
- Remind the user to run `Restore-Official-LarpCity.cmd` before playing normally.
