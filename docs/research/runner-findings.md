# LarpCity runner research

> The detailed research log: what the LarpCity runner can and cannot do for VR, and every experiment so far.
> For the plain-English plan, see [ROADMAP.md](../ROADMAP.md).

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

## Runner source map (`larpcity/larp` at `00af3db`)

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

## Eye-offset experiment: result (9 December 2026, target PC, game build 1.0.2.1)

**The rendered view did not move.** The run used branch `vr/eye-offset-experiment`, commit `3599727`, installed into the real runner with backups; see [Experimental install](#experimental-install-on-the-target-pc) below.

What the run showed:
- The game's slot-viewport refresh (`0x249_3310`) is **not called per frame** in game. The hook therefore moved to the render thread's frame begin (`frame_token_posting` in `apps/larp/src/hooks.rs`). That fires every frame and logs the game tick.
- It reached the two `g_frame_viewports_q` records in use and up to 10 slot viewports.
- The two records' layout was learnt from a non-identity camera: camera at `+0xC0`, view matrices at `+0x40` and `+0x140`, no composite matrix found. Their camera sat at about (0.4, −2.3, 1.8), near the world origin, while the player was out in the city. These records do not hold the live scene camera at frame begin.
- With the car parked, the offset file was switched through 0, +0.25, −0.25, +0.032, −0.032 and back to 0 while the game ran. The log confirms each change at a known game tick.
- The +0.25 m and −0.25 m captures are geometrically identical: the car does not move against the distant billboard pole. The log's per-frame count also reports 0 viewports moved while an offset was set.
- The game stayed stable throughout.

**Conclusion.** Neither `g_frame_viewports_q` nor the slot viewports is the camera the scene pass reads, at least at render-frame begin with frame generation off. The record that `dlssfg` reads describes the upscaler's view, not necessarily the scene's.

**Next step.** Find the live scene camera. The VISE camera sampler gives its world position, and a read-only external memory scan of the running `larp.exe` can then list every rigid 4×4 matrix at that position. Those are the candidate camera structs to hook instead.

## First live camera scan

On 9 December 2026, Rift S VR 0.2 reported the following gameplay camera poses. The scanner used sample 3 with a 0.15 m tolerance.

| Sample | Position (m) | Pitch, roll, yaw (rad) | FOV |
| --- | --- | --- | --- |
| 2 | (−662.904, 216.862, 4.664) | (−0.198, 0.000, 1.078) | 46.4° |
| 3 | (−667.249, 213.412, 4.416) | (−0.162, 0.000, 0.249) | 46.4° |

The first pass read 14.55 GB in 42.9 seconds. Of 1,548 matches, 132 were private row-major camera matrices, 248 were private row-major view matrices and 1,168 were mapped row-major view matrices. All 132 private cameras shared one allocation. Examples at allocation offsets +0x2FB1F800, +0x2FBB62F0 and +0x2FBD42F0 matched the sampled forward direction on −axis2 to 0.0° at the displayed precision. Of the 132 cameras, 118 had a private view match at camera +0x180, and 59 of those also had one at +0x280. Those distances can help recognise the layout in a fresh session.

In runner commit `00af3db`, the known viewport record has its camera at +0xC0 (`crates/larp-game/src/hooks.rs`). The earlier experiment found views at record +0x40 and +0x140, or −0x80 and +0x80 relative to that camera. That layout does not account for the repeated +0x180/+0x280 pair by itself. The existing `apps/larp/src/hooks.rs` camera callback reads a viewport for frame generation. A match in this scan does not establish that callback as its writer.

The sampled addresses were outside the title image range reported for this build and session (base 0x7FFE807D0000, size 184995840 bytes). A private allocation alone does not identify its allocator or writer. The driver recorded a subsequent 90.1° yaw change, then its log ended before the first follow result. The game restarted, invalidating the saved addresses. The first pass establishes camera copies in process memory. Identifying the writer and the copy consumed by the scene pass requires further evidence.

## Parked-car follow run and camera writer

The full driver completed on 9 December 2026 with the official runner, game build 1.0.2.1 and the default 0.15 m tolerance. The initial scan produced 1,411 matches. A 90.0° turn left 546, a downward tilt to −23.5° left 530, and a second 90.0° turn left 518. FOV stayed at 46.4°. Each move changed the sampled position as well as the orientation.

| Final matches | Camera matrices | View matrices |
| --- | ---: | ---: |
| Private allocation | 155 | 280 |
| Image-backed memory | 32 | 51 |

All final matches had the row-major 4×4 layout. Four private camera candidates had a position error of 0.000 m and a forward error of 0.0° on −axis2 at the precision of the final report. Their offsets in the allocation starting at `0x100200000` were `+0x1DCA1880`, `+0x1DCA19B0`, `+0x1EC07BD0` and `+0x2FA20370`. These offsets identify examples from this run only. The first two sit 0x130 bytes apart.

VISE reported title image base `0x7FFE807D0000` and size `0xB06D000`. Of the 83 image-backed matches, 82 fell inside the title image. Several matched the known viewport table in runner commit `00af3db` (`crates/larp-game/src/hooks.rs`). In slots 0–3, the camera at record +0xC0 tracked the live pose, as did a second camera at +0x1C0. The earlier frame-begin experiment and this scan observed those records at different times. Their ability to track the camera during free roam is established. Their role in the main scene draw is still open.

**A writer for three title-image candidates.** Static inspection of the installed game executable identified this path. All addresses below are title-relative RVAs for build 1.0.2.1.

| Candidate RVA | Code that fills it |
| --- | --- |
| `0x84DCE40` | Routine `0x97DB60` reads a 64-byte matrix from its second argument at +0xC0. It passes a stack copy and the destination to `0x9809F0` at call site `0x97F35B`. Stores at `0x980A59` and `0x980A5D` fill the two 32-byte halves. |
| `0x84DD420` | Call site `0x980B68` copies 0x370 bytes from `0x84DCE40` to this record using `memcpy`. The camera occupies its first 64 bytes. |
| `0x854FE90` | Call site `0x80D652` makes another 0x370-byte copy from `0x84DCE40` to this record. |

The first record has an identified input and two downstream copies. The scan establishes that all three followed the parked camera. The static analysis identifies code capable of filling them. It does not establish which calls ran during the scan or which buffer the main scene read.

**Gameplay sampler cross-check.** The installed VISE profile maps `GET_GAMEPLAY_CAM_COORD` to `0x3CD1E40`. Its helper reads a position field at object +0x1B0 through the pointer at image RVA `0x99FECE8`. A read-only lookup found no final candidate in the first 0x730 bytes starting at that object. The native can supply a reference pose independently of the matrix copies above.

**Next check.** Trace which viewport supplies the second argument to `0x97DB60` on the world-rendering path. On the runner side, `crates/larp-gpu/src/draw.rs::root_view` resolves a title buffer address for a draw's root constant-buffer view. Correlating a world draw's bound range and matrix contents with the same frame's camera would distinguish the scene consumer from copies used by other passes.

## Camera writer experiment: result (9 December 2026)

**The rendered view did not move.** Patch [`0005`](../../runner/patches/0005-LOCAL-VR-EXPERIMENT-eye-offset-on-the-title-s-camera.patch) (runner branch `vr/camera-writer-offset`, commit `45f1561`, larp.exe SHA-256 `6DC3…64DF`) detours title+0x97DB60. That function's only caller (`0x97DB10`) tail-jumps in with two register arguments: an object and a viewport. The function reads the viewport camera at +0xC0..+0xFF once, directly and through `0x980910`, and reads only near, far, FOV and flag scalars besides (+0x6D0..+0x716). The hook moves the position row along the right row for the duration of the call and restores it afterwards.

What the run showed (official 1.0.2.1 profile, frame generation off, car parked):
- The hook was placed at start-up and called **once per game tick**, always with the heap viewport `0x11ee02a00`.
- With the offset set, 240 calls were shifted, and the log confirms each offset change at a known tick.
- Captures at 0, 0, +0.25, −0.25, +0.032, −0.032 and 0 m were compared by measuring the horizontal shift of the parked car (x 800–1100, y 620–900 of the 1920×1080 capture) and of a distant building and towers. Every pair, including +0.25 against −0.25 m, gave **0 px** for both the near car and the far buildings. The two 0 m baselines also gave 0 px. Passing traffic changes the frames, but not where the parked car sits.

**Conclusion.** Neither the frame's viewport records (0001–0004) nor everything 0x97DB60 derives within its call steers the picture. The scene pass takes its camera from somewhere else, or from a copy made at a different time.

**Next step.** Work from the GPU side, where the runner sees every draw: find the constant-buffer range bound to a world draw (`crates/larp-gpu/src/draw.rs` `root_view`) that holds the camera's view or view-projection for the frame, and offset it there. That avoids having to know which of the game's many CPU-side copies the renderer reads.

## GPU camera finder (9 December 2026)

The runner sees every draw, so patches `0006`–`0008` add a read-only finder (`crates/larp-gpu/src/camfind.rs`). It is switched on by `LARP_CAMFIND=<folder>`, and a file named `now` in that folder opens a one-second window. During the window it searches the constant views each draw and dispatch binds for matrices lined up with the game camera, which it takes from the 0x97DB60 hook.

- **Root constant views:** the game binds none on these passes. Its constants come through **view tables** (`descriptor::view` gives `View::Constant(address, size)`).
- **Matches:** about 37,000 views were searched per window, with about 190 distinct hits. Every hit was *oriented* (lined up with the camera) and none carried the camera's world position, so the game renders **camera-relative**.
- **The per-view block (480 bytes)** is bound by many shaders, at for example `t1+32`, `t1+40` and `t1+128`. Its layout, using row vectors (`v·M`):

| Offset | Contents |
| --- | --- |
| `+0x000` | view rotation, translation row `(0,0,0,1)` |
| `+0x040` | projection: reverse-Z, infinite far, near 0.05 m, TAA jitter in row 2 |
| `+0x080` | camera rotation (rows right, up, back), then `(0,0,0,1)` |
| `+0x0C0` | minus the camera position, `w = 1` |
| `+0x0D0` | camera position relative to a tile origin |
| `+0x0E0` / `+0x120` | view and projection again, with a sub-millimetre residual translation |
| `+0x160` / `+0x1A0` | view-projection, without and with the residual |

- Another block holds the camera position at `+0x150`, and 656-byte blocks hold a view-projection about a point about 8 m ahead (at `+0x250`).

## GPU eye shift: result (9 December 2026)

Patch `0009` reads `LARP_EYE_GPU_FILE` live: `<metres> m` or `<metres> p`. Each per-view block a draw binds is checked (view and camera rotations transposed, both translation rows exactly `(0,0,0,1)`) and shifted once, in title memory, before the runner copies it for the card.
- **`m` mode** writes the translation rows: the view gets `(-d,0,0)`, and the view-projections get `-d ×` projection row 0.
- **`p` mode** moves the position vectors.

Results with the car parked, captures at 1920×1080, horizontal shift measured against the 0 m frames:

| Shift | Van (~8 m) | Wall corner (~16 m) | Truck (~40 m) | Dome building (~150 m) | Towers |
| --- | --- | --- | --- | --- | --- |
| +0.25 m `m` | −37 px | −14 px | −8 px | −2 px | 0 |
| −0.25 m `m` | +37 px | +21 px | +9 px | +2 px | 0 |
| +0.032 m `m` | −4 px | −2 px | −1 px | 0 | 0 |
| −0.032 m `m` | +4 px | +2 px | +1 px | 0 | 0 |
| ±0.25 m `p` | 0 | 0 | 0 | 0 | 0 |

- **This is real parallax.** The shift reverses with the sign, scales with the offset, and falls with distance. The pixel shifts match `1260 px × d / z` for the projection's `x` scale of 1.3125.
- The three 0 m frames agree at 0 px. The HUD does not move, and no tearing or misplaced geometry was seen.
- `p` mode does nothing, so shaders do not use those vectors for the camera offset.
- The game stayed responsive throughout. About 26,000 blocks were shifted in about 20 s, several per frame.

**Next (Phase 4/5):**
1. Render the frame twice per present with `−IPD/2` and `+IPD/2` (or alternate frames) and route each picture to its eye.
2. Check the passes that do not go through this block (shadows, screen-space effects, reflections) for one-eye artefacts.
3. Feed the headset's head pose into the block's rotation the same way.

## Headset: result (9 December 2026)

Patch `0010` (runner branch `vr/phase4-headset`, commit `15480e5`) adds `crates/larp-gpu/src/vr.rs` and `crates/larp-gpu/xr/xrbridge.c`:
- **Session:** a thread of its own loads `openxr_loader.dll` from beside `larp.exe`, makes an instance with `XR_KHR_D3D12_enable`, checks the runtime's adapter LUID against the game's device, and makes the session on that device with a direct queue of its own. Any failure is logged and retried every 5 s.
- **Picture:** `Host::present` copies the finished picture (HUD included) into one of three textures of ours. The VR thread copies the newest into the swapchain image, with its queue waiting on the game's graphics fence value from that present, and shows it as one quad layer.
- **Settings:** `LARP_VR_FILE` (`vr-experimentr.txt`), read about twice a second: `vr`, `screen = room|head|frame`, `distance`, `width = auto|fit|<m>`, `height`, `look`, `yaw`/`pitch`/`roll` scales, `recenter`, `srgb`.
- **Standalone check:** `xr/bridge_check.c` runs the bridge against the real runtime without the game: Oculus 1.208.0, Oculus Rift S, same adapter. The runtime offers swapchain formats 28 29 87 91 93 10 26 55 45 40 20 (no R10G10B10A2).

In game (game picture 3840×2160, format 28, swapchain format 29, then 28):
- The session ran at the Rift S's 80 fps: about 800 headset frames per 10 s, with the game supplying 30–60 new pictures a second; 0 frames skipped once tracking settled. The session pauses when the headset is taken off and resumes on its own.
- **The floating screen works and stays put in the room.** The game ran normally.
- **Colour:** with the sRGB swapchain the picture looked bland next to the monitor; with the linear one, a bit better but too bright. A plain copy cannot fix this; a colour pass with live controls is next.
- **Head look by turning the per-view block (`camfind::look_block`) failed.** The turn reached the game (about 1,400 blocks turned a second; logged yaw −34.9°, pitch 4.6°), and the main scenery followed the head. But the capture shows a black sky over most of the picture, smeared and doubled building windows (the temporal anti-aliasing reprojects with the unturned camera), and scenery missing where the game's own culling did not expect the camera to look. It also coincided with 31 `larp_gpu::regions` errors ("title memory read inside a buffer the GPU owns"). With `look = off` the picture recovered at once.
- **Conclusion:** the per-view block is fine for small eye shifts but not for turning the camera. Head look has to turn the game's own camera, before the game derives its sky, culling and history from it.

## Head look through the game camera and the colour pass: result (9 December 2026)

Patch `0011` (runner `vr/phase4-headset` at `3bf05cd`):
- **`look = game`:** `larp_hle::mousehook` hooks `look_pull` (title `0x140e4e3d0`), which fills each look camera's `LookInputBlock` with heading and pitch deltas in radians (left and up positive). The hook is now placed whenever `LARP_VR_FILE` is set, mouse or not. After the game's own call, `larp_gpu::vr::take_game_turn` adds the head's turn since that camera's last call and marks the block "looked lately" (`+0x8C`, `+0x90`, `+0x94`), as the mouse does. Recentring, pausing the session or changing the mode re-bases each camera, so it never jumps.
- **Colour pass:** the picture is drawn into the swapchain image (8-bit sRGB) with `(v - 0.5) * contrast + 0.5 + brightness`, then saturation about the Rec. 709 luma, then `pow(v, gamma)`, then sRGB decoding for the sRGB target. A test on the PC's card reads the pixels back: the defaults leave the picture unchanged. `scale` sets the image size (0.5 gives 1920×1080 from 3840×2160).

In game:
- The colour went from "still a bit dull" (contrast 1.1, saturation 1.2) to **"perfect"** at `contrast = 1.25`, `saturation = 1.45`, `gamma = 1.1`, brightness 0.
- **Head look works.** The game camera took about 30 turns a second (once per game tick); logged yaw −31.4°, pitch 51.9°. A capture with it on shows the sky, a clean picture without smearing, full scenery and the HUD. The headset ran at about 83 fps with almost no skipped frames, using `screen = frame`.
- The third-person camera orbits the player rather than turning at the eye, so head look is a look-around, not yet a seated VR view. The game also limits pitch, so a large head pitch is cut off. Phases 5 and 6 handle stereo and the seat view.

The settings file that passed is [`runner/vr.example.txt`](../../runner/vr.example.txt).

## Stereo from depth (route A): result (9 December 2026)

Patches `0012`–`0016` (runner `vr/phase4-headset` at `5d0972f`):
- **Inputs:** at the game's upscaler dispatch (`dlss.rs` calls `dlssfg::dispatched`, also with frame generation off) the depth is copied into a ring of four textures of ours, typeless so a shader can read it. The game's depth is `R32G8X24_TYPELESS` (format 19), reversed, near 0.05, far about 9400; at 1920×1080 it is 960×544. The copy joins the present that follows its list's submission. The HUD-less colour (`hudless.rs`) is kept too when it exists.
- **Warp:** per eye, a point at distance z moves on the screen by `e(1 − D/z)` (e: half the eye distance times `depth`, D: the screen's distance); in picture widths `a − b/z` with `a = e/width`, `b = eD/width`. The fast method (default) filters the depth into short ramps at edges, marches from the nearest shift to the farthest and takes the first surface met, then bisects; the search method keeps exact edges but sparkles on thin things. The pass runs once per game frame into a texture of ours; each headset frame copies it.
- **Checks on the PC's card:** a near block and far background, a slope, the game's depth formats, the game's own numbers for both eyes, and the saved files.

In the headset:
- **Judder at 4K:** the game ran at about 30 fps whatever stereo did, with the card 80–97% busy. At 1920×1080 it is smooth. The headset image then needs `scale = 1`.
- **Fence and tree sparkle, white streaks:** the first method filled gaps with the farthest point of the row (the sky). Filtering the depth and taking the first surface fixed it.
- **The screen's size jumped (3.7 m, 4.5 m, 1.05 m):** the fit width briefly also took its x scale from the upscaler dispatch's field of view, which differs. Pinned with `width = 3.81`; the code now reads the camera block only.
- **Flat picture:** in the fast method, the left eye's march started on the wrong side of zero and shifted the whole left picture by nearly one amount. Saved frames showed the eyes about 50 px apart everywhere (right eye left of left), while `view = depth` showed the shader reading the right distances. Fixed in `0016`; a saved frame then fits 31.8 − 78.5/z px, against 32.3 − 80.6/z designed.
- **Close things:** in a car the dashboard and wheel are 0.3–0.8 m away. At true scale they need large shifts and smear at their edges. `closest = 1.2` makes them clean but flat; `0.7` and `depth = 2` were rejected. The user kept `depth = 1`, `closest = 0.5`.
- **HUD:** at 1920×1080 the HUD-less capture finds no copy (`without HUD false`), so the minimap is warped with the scene.

The settings that passed are in [`runner/vr.example.txt`](../../runner/vr.example.txt).

## Experimental install on the target PC

The official runner has since been restored (verified SHA-256 `81C91BD9CB52651537B29D1D1E05B83B15B553514357D7AD21EEED4DB2C8F897`). The following describes the earlier experimental installation:
- `bin\larp.exe` is replaced. The original is `bin\larp.exe.official-v1.2.4`, SHA-256 `81C9…F897`.
- `bin\launch.ps1` has three added lines that set `LARP_EYE_OFFSET_FILE`, `LARP_CAPTURE` and `LARP_FRAME_GENERATION=off`. The original is `bin\launch.ps1.official-v1.2.4`.
- The offset is read live from `vr-experiment\eye-offset.txt` (metres, 0 = off). Captures go to `vr-experiment\captures`.
- `Restore-Official-LarpCity.cmd` in the runner folder puts both originals back.

## Eye-offset experiment: design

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
.\runner\staging\New-EyeOffsetStaging.ps1 -LarpExe <runner clone>\target\release\larp.exe -Staging <staging folder>
```

The script copies `bin\`, `mods\`, `data\`, the 6.8 GB `cache\`, `game-dir.txt` and `options.ini`, then puts the experimental `larp.exe` into the copy. Delete the staging folder to undo it. [`Start-EyeOffset.ps1`](../../runner/staging/Start-EyeOffset.ps1) starts the game with frame generation off and captures in `captures\<offset>\`. [`Capture-Now.cmd`](../../runner/staging/Capture-Now.cmd) saves the next frame by creating the runner's `now` file. A plain release build has no F7 capture key, and F7 also toggles first person.

What to look for:
- **The log reports a derived layout and the two captures differ:** a near windscreen pillar shifts against a distant landmark, by opposite amounts at `+0.032` and `-0.032`. Then one view can be steered. The next step is rendering both eyes for the same tick.
- **The log reports no layout:** the slot camera is not a rigid matrix, so the struct needs mapping by hand.
- **There is a layout but the picture does not move:** the scene camera comes from another copy, such as the `g_frame_viewports_q` record or a constant buffer, and the hook point must move there.

This experiment proves only that one view can be steered. Rendering both eyes for one tick remains the hard part.
