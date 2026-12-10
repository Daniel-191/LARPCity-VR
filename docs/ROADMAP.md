# Roadmap: Rift S VR for LarpCity

**Goal:** sit in a parked car in LarpCity free roam, wearing a Rift S, and see the city in real 3D: lean towards the dashboard and the windscreen pillar moves against a distant landmark, turn your head and the steering wheel stays centred.

This page is the full plan. Each phase says **why** it matters, **what to do**, and **how we know it's done**. Work top to bottom; a phase usually needs the one before it.

## Where we are now

```
Phase 0  Foundations                 ██████████  done
Phase 1  Prove the headset works     ██████████  done: tracking and stereo depth confirmed
Phase 2  Read the game camera        ██████████  done: position, rotation and FOV sampled
Phase 3  Find the real scene camera  ██████████  done: eye shift moves the picture with real parallax
Phase 4  Game picture in the headset ██████████  done: floating screen, head look turns the game camera
Phase 5  Real stereo (two eyes)      ██████░░░░  route A works with limits; route C ◀ NEXT
Phase 6  Comfort and controls        ░░░░░░░░░░
Phase 7  Easy install and release    ░░░░░░░░░░
Phase 8  Recording and more headsets ░░░░░░░░░░
```

**The short version:** the VR side (OpenXR, Rift S, stereo camera maths) is built and tested in simulation. The hard part is the game side. LarpCity has no VR support, so we have to patch its runner (`larp.exe`) to (a) move the game camera per eye and (b) send the image to the headset. Phase 3 found the camera the scene is really drawn with (a per-view constant block on the GPU side) and shifting it gives true parallax, Phase 4 put the game picture into the Rift S with head look through the game's own camera, and Phase 5's first route gives each eye its own picture from the game's depth. It still feels like a 3D screen, so the next job is drawing a real view per eye.

---

## Phase 0 – Foundations ✅ done

What exists today:

| Piece | Where | What it proves |
| --- | --- | --- |
| Seated cockpit camera maths | `src/cockpit.c`, `src/seated_view.c` | Two eye views from a car seat + head pose; head look never changes steering |
| Browser free-roam demo | `Play/Free-Roam.html` (source in `desktop/`) | The camera maths, compiled to WebAssembly, drives a playable walk/drive test |
| Cockpit replay | `Play/Cockpit-Replay.html` | Left/right eye images side by side for several head poses |
| OpenXR headset probe | `bin/rift-probe.exe`, `Play/Check-Rift-S.cmd` | Reports the VR runtime, headset name and eye texture sizes |
| Standalone VR cockpit | `bin/rift-cockpit.exe`, `Play/Run-VR-Cockpit.cmd` | Full OpenXR + D3D11 render loop with head tracking (passes against a simulated runtime) |
| Runner probe | `runner/probe/` | `larp.exe` uses D3D12 and has **no** stereo/VR path |
| VISE camera sampler | `vise/rifts_camera.luau` | Can read the game camera's position, rotation and FOV from a menu |
| Eye-offset experiment | `runner/patches/` | Moving `g_frame_viewports_q` / slot viewports does **not** move the rendered image |

---

## Phase 1 – Prove the headset works ✅

**Why:** everything later assumes the Rift S runs OpenXR apps on this PC.

- [x] Start the **Meta Quest Link / Oculus** PC app with the Rift S connected, Oculus set as the active OpenXR runtime.
- [x] Run `Play/Check-Rift-S.cmd`. **Passed on 9 Dec 2026:** runtime `Oculus`, headset `Oculus Rift S`, position + orientation tracking, recommended eye texture 1648×1776.
- [x] Run `Play/Try-Stereo-Cubes.cmd`. **Passed on 9 Dec 2026:** cubes render in the Rift S and stay put as you move.
- [x] Run `Play/Run-VR-Cockpit.cmd`. **Passed on 9 Dec 2026:** 80 fps, the cockpit stays fixed in the room, and leaning splits the near orange cross from the far post. (The thin wheel circle alone was too hard to judge, so the cross was added as a clear depth target.)
- [ ] File a *Hardware test report* issue with the results.

**Done when:** the VR cockpit renders in the Rift S with correct head tracking and depth.

## Phase 2 – Read the game camera ✅

**Why:** before we can move the camera, we need its true position in the world to recognise it in memory.

- [x] Install VISE v0.3.1 (game profile 1.0.2.1) into the runner.
- [x] Copy `vise/rifts_camera.luau` into the runner's `bin\scripts\` folder (see README).
- [x] Sample the gameplay camera in free roam with *Rift S VR 0.2* and verify that the turn action changes yaw (90.1° measured).
- [x] Record two camera poses and FOV for Phase 3. See [the first live scan](research/runner-findings.md#first-live-camera-scan).

**Done when:** we have the scene camera's world position and rotation for a known spot.

## Phase 3 – Find the real scene camera ✅

**Why:** our eye-offset patch moved camera records the renderer doesn't actually draw from. We need the matrix the scene pass really reads. Details: [research/runner-findings.md](research/runner-findings.md).

- [x] Write a **read-only** memory scanner that lists camera and view matrices at the sampled position. [`runner/camscan`](../runner/camscan/README.md) passed its fixture tests and found 1,548 candidates on its first live scan.
- [x] Re-sample after moving the camera and keep the matrices that followed it. The [parked-car run](research/runner-findings.md#parked-car-follow-run-and-camera-writer) narrowed 1,411 matches to 518 across two turns and a tilt.
- [x] Map a title-image camera candidate to a writer. The game fills the matrix at RVA `0x84DCE40` from a viewport's +0xC0 field and has two identified downstream copies.
- [x] Check the candidates in the runner source: the GPU constant buffer won (below).
- [x] Retarget the eye-offset patch to the camera writer (patch `0005`, title+0x97DB60). **Result: the picture did not move** (0 px parallax at ±0.25 m); see [the run](research/runner-findings.md#camera-writer-experiment-result-9-december-2026).
- [x] Find the camera the scene pass reads on the GPU side. A read-only finder (patches `0006`–`0008`) found a 480-byte **per-view block** every world shader reads through its view table. The game renders camera-relative, so its matrices carry no translation.
- [x] Shift the eye in that block, live from a file (patch `0009`). **Result: real parallax.** At ±0.25 m the van ~8 m away moves ∓37 px while far buildings stay put; at ±0.032 m it moves ∓4 px. See [the run](research/runner-findings.md#gpu-eye-shift-result-9-december-2026).

**Done when:** the two captures differ, and a near pillar shifts against a distant landmark in **opposite** directions. That means we can steer one eye.

## Phase 4 – Game picture in the headset (mono) ✅

**Why:** get *something* into the Rift S early, even flat, to work on tracking, pacing and comfort in parallel with stereo.

- [x] In the runner fork, start an OpenXR session using the game's D3D12 device (`XR_KHR_D3D12_enable`). Patch `0010`: a C bridge with the loader loaded at run time, retried every 5 s, the game unaffected on failure.
- [x] At `Host::present` (`crates/larp-gpu/src/host.rs`), copy the frame into an OpenXR swapchain beside the normal window copy (via three textures of our own and a queue of our own, behind the game's graphics fence).
- [x] Show it first as a large floating screen (quad layer). **Passed on 9 Dec 2026:** the game shows in the Rift S at 80 fps, the screen stays put in the room, the game runs normally. Settings (screen placement, size, distance, colour) are read live from `vr.txt`.
- [x] **Colour:** bland with a plain sRGB copy, too bright with a linear one. Patch `0011` draws the picture through a colour pass with live controls. **Passed on 9 Dec 2026:** "perfect" at `contrast = 1.25`, `saturation = 1.45`, `gamma = 1.1`, drawn at half size (1920×1080).
- [x] Feed headset rotation into the game camera so looking around works. Turning the GPU per-view block failed (black sky, smeared buildings, missing scenery). Patch `0011` adds the head's turn to the game's own look input instead, as the mouse camera does. **Passed on 9 Dec 2026:** the view turns with the head, with the sky, anti-aliasing and scenery intact. The tested settings are in [`runner/vr.example.txt`](../runner/vr.example.txt).
- [x] Reuse `src/headset/frame.c`'s logic (one predicted display time, no new head turn from untracked poses), ported to Rust.

**Done when:** the game shows in the headset and head look turns the in-game view.

## Phase 5 – Real stereo (two eyes) 🟨 route A done, with limits

**Why:** this is the actual VR. Three routes, cheapest first:

| Route | How | Trade-off |
| --- | --- | --- |
| **A. Depth reprojection** (try first) | Make the second eye from depth + motion vectors + camera, which `larp_gpu` already has for DLSS frame generation (`dlssfg.rs`) | Both eyes from one instant, but gaps appear around near objects |
| **B. Alternate-eye rendering** | Offset the camera left on even frames, right on odd | Easy, but each eye is a different moment; poor while driving |
| **C. True dual render** | Record the scene pass twice per tick, one per eye | Only real stereo; needs deep knowledge of the game's renderer |

- [x] Prototype Route A in the fork. Patches `0012`–`0016`: the depth is copied at the game's upscaler dispatch; a pass draws a left and a right picture side by side, warped by depth, shown as one quad layer per eye. Live settings `stereo`, `ipd`, `depth`, `closest`, `method`, `hud`; `dump` saves both eyes and the depth for checking. **Passed on 9 Dec 2026** at true scale (`depth = 1`, `closest = 0.5`): the user sees depth; measured on a saved frame, the eyes differ by 31.8 − 78.5/z px against 32.3 − 80.6/z designed.
- [x] Run the game at 1920×1080, not 4K: at 4K the game ran at about 30 fps and head look juddered.
- [ ] Limits of route A, found in the headset: very close things (cockpit, a gun when aiming) smear at their edges, and capping near depth (`closest = 1.2`) makes them flat; some shimmer on thin edges (the depth is half the picture's resolution). It feels like a 3D film on a screen, not like being there.
- [ ] Use per-eye FOV and eye positions from OpenXR (not a fixed 64 mm).
- [ ] Use `g_frame_game_tick_count` to check both eyes come from the same tick.
- [ ] Investigate Route C once A works. This is now the main next step: a real view per eye at the headset's field of view.

**Done when:** the **parked-car test** passes: lean to the dashboard, depth against a distant landmark is correct, steering stays centred while you look around.

## Phase 6 – Comfort and controls ⬜

- [ ] Frame pacing: the Rift S runs at 80 Hz, and the game currently presents about every 19.6 ms (~51 fps). Rely on Oculus ASW, or cap the game to 40 fps for 2:1 reprojection.
- [ ] Turn off things that make VR sick: motion blur, camera shake, auto-centring in vehicles (`larp_hle::vehicle`).
- [ ] Put the HUD on its own flat layer at a comfortable distance (HUD-less colour already exists in `hudless.rs`). At 1920×1080 the HUD-less capture finds no copy, so the HUD is warped with the scene.
- [ ] Recenter on a key / controller button; remember the seat position.
- [ ] Map Touch controllers to gamepad input (optional; keyboard/pad is fine at first).
- [ ] On-foot mode (snap turn, comfort vignette) after driving works.

## Phase 7 – Easy install and release ⬜

- [ ] Publish the runner fork on GitHub (GPL-3.0) instead of keeping patches here.
- [ ] One `Install-VR.cmd` that backs up `larp.exe` and `launch.ps1`, installs the VR runner + VISE sampler, and one `Uninstall-VR.cmd` that restores them.
- [ ] A GitHub Release zip containing only our own code and the OpenXR loader, never game files.
- [ ] GitHub Actions CI to run the C, Node and Rust tests on every PR.
- [ ] Turn the README's "What works" table into the release notes.

## Phase 8 – Recording and more headsets ⬜

**Why:** let people share what they see in VR, and let players without a Rift S use the mod.

- [ ] **Record from the headset's point of view.** Save what the player sees (one eye, or a stabilised view) to a video file, with an option to also show it in a desktop window for streaming. A key toggles recording on and off.
- [ ] **Support a wide range of VR headsets.** Stay on standard OpenXR with no Rift S assumptions: read refresh rate, eye resolution, FOV and IPD from the runtime, and handle other controllers. Test with SteamVR, Meta Quest (Link / Air Link), Windows Mixed Reality and Virtual Desktop, and list the tested headsets in the README.

---

## Out of scope

Story missions and online play. Redistributing any game or LarpCity files.

## Open questions

- Is the scene camera a CPU-side struct we can hook, or only a GPU constant buffer? This decides how Phase 3 to Phase 5 work.
- Can the game render at the Rift S eye resolution (1280×1440 ×2) at a usable frame rate on this machine?
- Should the runner fork live under this GitHub account or a separate org?
