# Runner eye-offset experiment patches

Four patches for the GPL-3.0 LarpCity runner ([larpcity/larp](https://github.com/larpcity/larp)) at commit `00af3db`. That is the commit of the LarpCity v1.2.4 Windows NVIDIA release. The patches add the local VR experiment `LARP_EYE_OFFSET_M` / `LARP_EYE_OFFSET_FILE`, which moves the game's viewport camera sideways and logs what it finds. They are a research tool and are not meant for upstream.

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

**Result on the target PC:** the game ran stably, but the rendered view did not move. These viewports are not the scene camera; see "Eye-offset experiment: result" in [docs/research/runner-findings.md](../../docs/research/runner-findings.md). The next step is in the [roadmap](../../docs/ROADMAP.md) (Phase 3).
