<h1 align="center">LARPCity VR</h1>

<p align="center"><strong>Head-tracked LarpCity free roam on the Oculus Rift S</strong></p>

<p align="center">
  <a href="#current-status">Current status</a> ·
  <a href="#try-the-demos">Try the demos</a> ·
  <a href="#gameplay-captures">Gameplay</a> ·
  <a href="docs/ROADMAP.md">Roadmap</a>
</p>

![Third-person LarpCity gameplay showing a sports car on a sunlit, tree-lined street](docs/media/free-roam-driving.jpg)

## Current status

**The game runs on a floating 2D screen inside the Rift S.** Turn your head and the in-game camera looks around. The experiment has been tested in offline free roam on Windows.

| Feature | Where it stands |
| --- | --- |
| Head tracking | Looking left, right, up or down turns the game's camera. In third person, the camera still orbits the character. |
| Gameplay controls | Use keyboard and mouse. Rift S Touch controllers are unsupported for gameplay. |
| 3D depth and leaning | The game sends the same picture to both eyes. Stereo depth and leaning around the cockpit are still in development. |
| Availability | The in-game prototype requires a custom runner build. The browser demo and headset checks are ready to try from this repo. |

**Next milestone is stereo depth.** The first test is to lean in the driver's seat and see the dashboard shift against the street outside. [Follow the roadmap](docs/ROADMAP.md).

## Try the demos

[**Download the ZIP**](https://github.com/Daniel-191/LARPCity-VR/archive/refs/heads/main.zip), extract it, then open the `Play` folder. The demos use their own test scenes and work without a LarpCity installation.

### Without a headset

Open [`Play/Free-Roam.html`](Play/Free-Roam.html) from the extracted folder. Walk to the orange car's driver door and press **E** to get in.

| Action | Controls |
| --- | --- |
| Walk or drive | **W A S D** |
| Look around | Drag the mouse or use the **arrow keys** |
| Enter or exit the car | **E** by the driver's door, or while stopped |
| Brake | **Space** |
| Lean or recenter | **J / L** to lean, **R** to recenter |

Open [`Play/Cockpit-Replay.html`](Play/Cockpit-Replay.html) to compare the left and right eye views as the driver's head moves.

### With a Rift S

1. On 64-bit Windows 10 or 11, connect the Rift S and open the **Meta Quest Link** (Oculus) PC app. In **Settings → General**, set Oculus as the active **OpenXR Runtime**.
2. Run [`Play/Check-Rift-S.cmd`](Play/Check-Rift-S.cmd) to confirm the runtime sees your headset. It saves its results as `Play/rift-report.txt`.
3. Run [`Play/Try-Stereo-Cubes.cmd`](Play/Try-Stereo-Cubes.cmd) to check tracking in a simple scene, then close it.
4. Run [`Play/Run-VR-Cockpit.cmd`](Play/Run-VR-Cockpit.cmd). Lean sideways and watch the orange cross shift against the far blue post. With the console focused, press **R** to recenter or **Q** to quit.

If the check reports that the runtime is unavailable (`-51`), make sure the Meta app is running and Oculus is set as the active OpenXR runtime. You can share the result through the [hardware test form](https://github.com/Daniel-191/LARPCity-VR/issues/new?template=headset_test.yml).

## Gameplay captures

These screenshots show the desktop game feed from offline free roam. The GIF is a short time-lapse assembled from consecutive captures of traffic passing a parked van.

<p align="center">
  <a href="docs/media/free-roam-on-foot.jpg"><img src="docs/media/free-roam-on-foot.jpg" width="48%" alt="Player on foot beside several vehicles at a city intersection"></a>
  <a href="docs/media/free-roam-traffic.gif"><img src="docs/media/free-roam-traffic.gif" width="48%" alt="Three-second time-lapse of traffic passing a parked white van in LarpCity"></a>
</p>

## Build the in-game prototype

The Rift S integration uses an experimental build of the separate LarpCity runner. The tested setup used LarpCity v1.2.4 with an NVIDIA GPU. Build instructions, settings and test results are available here.

- [Build the patched runner](runner/patches/README.md)
- [Use the tested headset settings](runner/vr.example.txt)
- [Read the in-game test results and setup notes](docs/research/runner-findings.md#headset-result-9-december-2026)

<details>
<summary>Sample the game camera with VISE</summary>

1. With VISE v0.3.1 and game profile 1.0.2.1, copy [`vise/rifts_camera.luau`](vise/rifts_camera.luau) into the `scripts` folder next to `larp.exe`.
2. Park in free roam. Press **F4** or **Insert** and choose **Extensions & Custom Menus → Rift S VR 0.2 → Sample game camera**. The turn and tilt actions move the camera before taking a reading.
3. Check `vise.log` next to `larp.exe`. To remove the sampler, delete `rifts_camera.luau` and restart the game.

</details>

## Contribute

Have a Rift S? Run the headset check and share your results. Remove personal paths and usernames from logs before posting. [Hardware test form](https://github.com/Daniel-191/LARPCity-VR/issues/new?template=headset_test.yml) · [Report a bug](https://github.com/Daniel-191/LARPCity-VR/issues/new?template=bug_report.yml).

For code and documentation contributions, see the [contributing guide](CONTRIBUTING.md) and [development guide](docs/DEVELOPMENT.md). Report security issues privately using [SECURITY.md](SECURITY.md).

## Credits and licence

LARPCity VR is an independent community project. Game and runner files are obtained separately. Keep game binaries, extracted assets, keys and firmware out of contributions.

- Project code is licensed under the [GNU GPL v3.0](LICENSE).
- The bundled OpenXR headers, loader and Khronos sample use the [OpenXR SDK licence](vendor/share/doc/openxr/LICENSE).
- The optional camera sampler uses the menu bridge from your own [VISE v0.3.1](https://github.com/letilav0/VISE/tree/v0.3.1) installation.

For rights concerns, see [GitHub's takedown process](https://docs.github.com/en/site-policy/content-removal-policies/dmca-takedown-policy).
