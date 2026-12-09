# LARPCity VR

Experimental headset support for **offline LarpCity free roam** on Windows. The Oculus Rift S shows the game on a floating 2D screen, and turning your head moves the in-game camera.

[Current status](#current-status) · [Install and run](#install-and-run) · [Roadmap](docs/ROADMAP.md) · [Report an issue](https://github.com/Daniel-191/LARPCity-VR/issues/new/choose)

## Current status

| Feature | What to expect |
| --- | --- |
| Game view | A flat screen inside the Rift S. Both eyes see the same game image. |
| Head tracking | Look left, right, up or down to turn the game camera. In third person it still orbits your character. |
| Controls | Use the keyboard and mouse for gameplay. Rift S Touch controllers are unsupported. |
| Depth and leaning | Stereoscopic 3D and leaning around the cockpit are still in development. |
| Hardware tested | Oculus Rift S, Windows and an NVIDIA GPU, using the LarpCity v1.2.4 runner. |

The next milestone is a stereo view from the driver's seat, with the dashboard shifting against the street outside as you lean. [See the roadmap](docs/ROADMAP.md).

## Install and run

The in-game prototype currently requires **building the runner from source**. Start with a working **LarpCity v1.2.4 NVIDIA installation** and your own game files.

### 1. Set up the headset

Connect your **Oculus Rift S** and open the **Meta Quest Link** (Oculus) PC app. In **Settings → General**, set Oculus as the active **OpenXR Runtime**. Confirm the headset shows as connected before launching the game.

### 2. Build the patched runner

You need 64-bit Windows, Git with your name and email configured, Rust installed through rustup, and Visual Studio 2022 C++ Build Tools with the Windows SDK. The runner pins Rust 1.98.1.

[Download this repository](https://github.com/Daniel-191/LARPCity-VR/archive/refs/heads/main.zip), extract it, then open PowerShell in the extracted folder. The commands below clone the runner into a new sibling folder, apply this project's patches in order and build `larp.exe`.

```powershell
$projectDir = (Get-Location).Path
$runnerSource = Join-Path (Split-Path $projectDir -Parent) 'larp-runner-src'
$patches = Get-ChildItem (Join-Path $projectDir 'runner\patches') -Filter '*.patch' |
    Sort-Object Name | Select-Object -ExpandProperty FullName

if (Test-Path -LiteralPath $runnerSource) { throw "Use a new folder for $runnerSource" }
git clone https://github.com/larpcity/larp.git $runnerSource
if ($LASTEXITCODE -ne 0) { throw 'Runner clone failed' }
Set-Location -LiteralPath $runnerSource -ErrorAction Stop
git switch -c rift-s-prototype 00af3db
if ($LASTEXITCODE -ne 0) { throw 'Runner checkout failed' }
git am @patches
if ($LASTEXITCODE -ne 0) { throw 'Applying the runner patches failed' }
cargo build --release -p larp
```

The build produces `target\release\larp.exe` inside `larp-runner-src`. [Runner patch notes](runner/patches/README.md)

### 3. Install it into a separate game setup

1. In File Explorer, make a separate copy of your working **LarpCity installation folder**. This is the folder containing both `series-x.cmd` and `bin`.
2. In the copy, replace `bin\larp.exe` with the executable you built. Put this repository's [`bin/openxr_loader.dll`](bin/openxr_loader.dll) beside it.
3. Copy [`runner/vr.example.txt`](runner/vr.example.txt) into the root of the copied installation and rename it to `vr.txt`. Keep `vr = on` and `look = game` for the first launch.
4. In the copied installation, open `bin\launch.ps1` in a text editor. Add these lines directly below the line that sets `$env:LARP_TRAINER`.

   ```powershell
   $env:LARP_VR_FILE = Join-Path $here 'vr.txt'
   $env:LARP_FRAME_GENERATION = 'off'
   ```

### 4. Launch and try head look

Run `series-x.cmd` from the **copied installation**, enter offline free roam, and put on the Rift S. You should see the game in the headset. Turn your head and check that the game camera follows.

- **The headset stays blank.** Check the active OpenXR runtime, confirm the loader DLL is beside the patched executable, and verify that the copied launcher points to `vr.txt`. Look in `logs/play.log` in the copied installation for VR messages.
- **Recenter the view.** Face forward and increase the `recenter` number in `vr.txt`. The runner reads changes while it runs.
- **Turn the headset output off.** Set `vr = off` in `vr.txt`. To return to your regular setup, use the launcher in your original installation.

## Project links

- [Roadmap](docs/ROADMAP.md)
- [In-game headset test results](docs/research/runner-findings.md#headset-result-9-december-2026)
- [Contributing](CONTRIBUTING.md) and [development guide](docs/DEVELOPMENT.md)
- [Report an issue](https://github.com/Daniel-191/LARPCity-VR/issues/new/choose) or [report a security concern privately](SECURITY.md)

LARPCity VR is an independent community project. Game and runner files are obtained separately. Project code is licensed under the [GNU GPL v3.0](LICENSE). The bundled loader uses the [OpenXR SDK licence](vendor/share/doc/openxr/LICENSE).
