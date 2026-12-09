# Runner eye-offset experiment patches

Sixteen patches for the GPL-3.0 LarpCity runner ([larpcity/larp](https://github.com/larpcity/larp)) at commit `00af3db`. That is the commit of the LarpCity v1.2.4 Windows NVIDIA release. The patches add the local VR experiment `LARP_EYE_OFFSET_M` / `LARP_EYE_OFFSET_FILE`, which moves the game's viewport camera sideways and logs what it finds. They are a research tool and are not meant for upstream.

```powershell
git clone https://github.com/larpcity/larp.git larp-runner-src
cd larp-runner-src
git switch -c vr/eye-offset-experiment 00af3db
git am <path to this folder>\*.patch
cargo build --release -p larp
```

The pinned toolchain is Rust 1.98.1, and a build takes about a minute. The patches apply cleanly to `00af3db`, and the result is identical to the tested branch.

| Patch | Change |
| --- | --- |
| 0001 | `apps/larp/src/eyeoffset.rs`: matrix detection and the offset, hooked into the slot-viewport refresh |
| 0002 | Reads the offset live from a file, so it can change while the game runs |
| 0003 | Applies the offset at each render-thread frame begin (`frame_token_posting`), including the frame's `g_frame_viewports_q` records |
| 0004 | Learns each viewport's layout only from a real in-game camera, not a loading screen's identity matrix |
| 0005 | Hooks the game's camera writer (title+0x97DB60) and shifts the viewport camera's position row only while that call runs. This is the default; `LARP_EYE_OFFSET_HOOK=frame` selects the 0003 path. Tested branch: `vr/camera-writer-offset` |
| 0006 | `crates/larp-gpu/src/camfind.rs`: read-only camera finder (`LARP_CAMFIND`) over the draws' root constant views |
| 0007 | The finder also reads the view tables' constant views, which is where this game's constants are |
| 0008 | The finder searches for the camera position and dumps the blocks it hits |
| 0009 | **Live GPU eye shift** (`LARP_EYE_GPU_FILE`, `<metres> m`) on the per-view block: gives real parallax. Tested branch: `vr/camera-writer-offset` at `aae7918` |
| 0010 | **Game picture in the headset** (`LARP_VR_FILE`, read live): `crates/larp-gpu/src/vr.rs` and the OpenXR bridge `crates/larp-gpu/xr/xrbridge.c` (needs `openxr_loader.dll` beside `larp.exe`). Shows the game as a quad layer; head look by turning the per-view block is included but glitches, so leave `look = off`. Tested branch: `vr/phase4-headset` at `15480e5` |
| 0011 | **Head look through the game's own camera** (`look = game`): the head's turn goes into the game's look input (`larp_hle::mousehook`, the hook is placed whenever `LARP_VR_FILE` is set). Plus a **colour pass** with live `brightness`, `contrast`, `saturation`, `gamma` and `scale`. Tested branch: `vr/phase4-headset` at `3bf05cd` |
| 0012 | **Stereo from depth** (`stereo = on`): depth copied at the upscaler dispatch, a left and a right picture warped by depth, one quad layer per eye. Settings `ipd`, `depth`, `hud`, `steps` |
| 0013 | Cheaper, steadier stereo: drawn once per game frame, the fast method (`method = fast`, `closest`), gaps filled from beside the edge; the fit width reads the camera block only |
| 0014 | `dump = <n>`: saves the headset picture and the depth beside `vr.txt`, with the depth's spread in the log |
| 0015 | `view = depth`: shows the distance the stereo pass reads; a dump logs the pass's numbers per eye |
| 0016 | Fixes the fast method for the left eye (the picture looked flat). Tested branch: `vr/phase4-headset` at `5d0972f` |

**Result on the target PC:** 0001–0005 did not move the picture (neither the viewports nor the camera writer's output is the scene camera). **0009 does:** shifting the GPU per-view block gives real parallax; see "Eye-offset experiment: result" in [docs/research/runner-findings.md](../../docs/research/runner-findings.md). The next step is in the [roadmap](../../docs/ROADMAP.md) (Phase 3).

**Patch 0010 on the target PC:** the game shows on a floating screen in the Rift S at 80 fps and the game runs normally. Turning the per-view block for head look broke the sky, the temporal anti-aliasing and the scenery culling; see "Headset: result" in the findings.

**Patches 0012–0016 on the target PC:** each eye gets its own picture and the user sees depth, at 1920×1080 with `stereo = on`, `depth = 1`, `closest = 0.5`, `scale = 1`, `width = 3.81`. Close things smear at their edges; see "Stereo from depth (route A): result" in the findings.

**Patch 0011 on the target PC:** head look turns the game's camera with the sky, anti-aliasing and scenery intact, and the colour pass matched the monitor at `contrast = 1.25`, `saturation = 1.45`, `gamma = 1.1`. The tested settings file is [`../vr.example.txt`](../vr.example.txt); `openxr_loader.dll` must sit beside `larp.exe`.
