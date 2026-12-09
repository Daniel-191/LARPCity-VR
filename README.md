<p align="center">
  <img src="docs/branding/leonida-vr-icon.png" width="112" height="112" alt="">
</p>

<h1 align="center">Leonida VR</h1>

<p align="center"><strong>Head-tracked LarpCity free roam for the Oculus Rift S.</strong></p>

<p align="center">
  <img src="https://img.shields.io/badge/Windows-64--bit-0078D4" alt="Windows 64-bit">
  <a href="#current-status"><img src="https://img.shields.io/badge/Status-Experimental-B7791F" alt="Status: experimental"></a>
  <a href="LICENSE"><img src="https://img.shields.io/badge/License-GPL--3.0-536471" alt="License: GPL 3.0"></a>
</p>

<p align="center"><strong><a href="#install-and-run">Build and install the Rift S prototype</a></strong></p>

## Current status

Play offline free roam on a floating screen inside the Rift S, with depth: each eye gets its own picture. Turn your head to look around using the game's camera.

| Feature | What to expect |
| --- | --- |
| Game view | A floating screen inside the Rift S. Each eye gets its own picture, made from the game's depth, so near things stand out from far ones. Very close things (the car's dashboard, a gun when aiming) smear a little at their edges. |
| Head tracking | Look left, right, up or down to turn the game camera. In third person it still orbits your character. |
| Controls | Use the keyboard and mouse for gameplay. Rift S Touch controllers are unsupported. |
| Depth and leaning | Stereo depth works like a 3D film on a big screen. Leaning around the cockpit and a full field of view are still in development. |
| Hardware tested | Oculus Rift S, Windows and an NVIDIA GPU, using the LarpCity v1.2.4 runner. |

The next milestone is the game drawing a real view for each eye at the headset's full field of view, so it stops feeling like a screen. [See the roadmap](docs/ROADMAP.md).

## Install and run

The in-game prototype currently requires **building the runner from source**. Start with a working **LarpCity v1.2.4 NVIDIA installation** and your own game files.

### 1. Set up the headset

Connect your **Oculus Rift S** and open the **Meta Quest Link** (Oculus) PC app. In **Settings → General**, set Oculus as the active **OpenXR Runtime**. Confirm the headset shows as connected before launching the game.

### 2. Build the patched runner

You need 64-bit Windows, Git with your name and email configured, Rust installed through rustup, and Visual Studio 2022 C++ Build Tools with the Windows SDK. The runner pins Rust 1.98.1.

[Download the Leonida VR source](https://github.com/Daniel-191/Leonida-VR/archive/refs/heads/main.zip), extract it, then open PowerShell in the extracted folder. The commands below clone the runner into a new sibling folder, apply Leonida VR's patches in order and build `larp.exe`.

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
- [Report an issue](https://github.com/Daniel-191/Leonida-VR/issues/new/choose) or [report a security concern privately](SECURITY.md)

Leonida VR is an independent community project. Game and runner files are obtained separately. Project code is licensed under the [GNU GPL v3.0](LICENSE). The bundled loader uses the [OpenXR SDK licence](vendor/share/doc/openxr/LICENSE).
