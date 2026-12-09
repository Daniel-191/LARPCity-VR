# larp-camscan: find the live scene camera

A **read-only** tool for [Phase 3](../../docs/ROADMAP.md#phase-3--find-the-real-scene-camera--current-blocker). It searches the memory of a running `larp.exe` for every matrix that places the camera where the VISE sampler says it is. Then it narrows that list to the copies that follow the camera when it moves.

It opens the game with *query* and *read* rights only, so it cannot write to, pause or inject into the game. Addresses it finds are only valid until the game restarts.

## What it looks for

The camera's world position, as a rigid transform with an orthonormal rotation, in six forms:

| Form | Layout | Camera position |
| --- | --- | --- |
| `row4x4-camera` | 4×4, rows right, up, back, position (the layout of the game's camera record) | 4th row |
| `row4x4-view` | its inverse, row-vector convention | `-t·Rᵀ` |
| `col3x4-camera` / `col3x4-view` | 3×4 or 4×4 with translation in the 4th column | 4th column / `-Rᵀt` |
| `packed4x3-camera` / `packed4x3-view` | 12 packed floats: three rotation rows, then translation | last three floats / `-t·Rᵀ` |

With `--vectors` it also lists bare float triples equal to the position (common in GPU constant data, and noisy). View-projection composites are not rigid and are not matched.

For each candidate it prints which of its axes points along the camera direction from the sample (for example `-axis2 0.4°`), so a copy that has the right position but a stale rotation stands out.

## Use

1. Build once: `cargo build --release` in this folder.
2. For a hands-off run, park in free roam with **Rift S VR 0.2** loaded, double-click **`Find-Camera.cmd`**, approve the Windows elevation prompt and leave the mouse idle. The driver samples, scans, turns, tilts and turns again. Read `camscan-last.txt` for the results. For a manual run, start with *Rift S VR 0.2 → Sample game camera* and continue below.
3. Double-click **`Scan-Camera.cmd`**. LarpCity runs as administrator, so Windows asks for admin rights first. The results go to `camscan-last.txt`, and the candidate list to `camscan-candidates.txt`.
4. Turn the camera, take another sample, then double-click **`Follow-Camera.cmd`**. Only the candidates that moved to the new sample are kept. Repeat until a handful are left.

Both scripts pass options through, for example `Scan-Camera.cmd --sample 2 --tol 0.3 --vectors`. Run `larp-camscan help` for all commands (`samples`, `scan`, `follow`, `show`).

## Tests

`cargo test --release` runs unit tests for the matrix maths and the `vise.log` parser, plus an end-to-end test. That test starts the tool's hidden `fixture` mode as a second process holding two cameras and a static decoy, scans it, moves the cameras, and checks that `follow` keeps the two and drops the decoy.
