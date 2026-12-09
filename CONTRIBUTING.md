# Contributing to LarpCity VR

Thanks for your interest in helping. This is a small, experimental community project, so clear and focused contributions are the most useful.

## Ground rules

- **Scope:** offline free roam only. Story missions and online play are out of scope.
- **No proprietary material, ever.** Don't commit, attach or link game executables, extracted assets, audio, maps, decrypted packages, console firmware, keys, or instructions for bypassing access controls. PRs or issues containing these will be closed and the content removed.
- **Licence:** by contributing you agree your work is released under the project's [GPL-3.0 licence](LICENSE). Third-party code must be GPL-3.0 compatible and keep its licence and notices.
- **Be respectful.** Everyone taking part is expected to follow the [Code of Conduct](CODE_OF_CONDUCT.md).
- **Security issues** go through [private reporting](SECURITY.md), never public issues.

## Ways to help

- **Test on real hardware.** The headset probe and VISE sampler still need physical Rift S results. Use the *Hardware test report* issue form.
- **Report bugs** with the *Bug report* form: version, steps, and log lines.
- **Pick up an issue** labelled `good first issue` or `help wanted`. Comment first so work isn't duplicated.
- **Propose bigger changes in an issue before coding,** especially anything touching the cockpit camera maths or the render path.

## Development setup

See the [development guide](docs/DEVELOPMENT.md) for the folder map, architecture and every build/test command. The quick ones:

| Goal | Command (from the repository root) |
| --- | --- |
| Build everything and run all tests (Windows) | `scripts\test-windows.cmd` |
| Driving sequence and bundled camera tests | `node tests/desktop_test.cjs` |
| Browser control tests (needs Playwright) | `python tests/desktop_browser.py /path/to/chromium` |
| Rebuild the desktop page (Zig 0.13.0) | `python desktop/build.py /path/to/zig` |

Check the [roadmap](docs/ROADMAP.md) to see which phase is in progress before picking up work.

## Pull request workflow

1. Fork the repo and create a branch from `main` (e.g. `fix/steering-drift`, `feat/lean-smoothing`).
2. Keep each PR to one change. Small PRs get reviewed faster.
3. Run the tests above that relate to your change.
4. Write commit messages in the imperative mood: `Fix eye offset when recentering`.
5. Open the PR, fill in the template, and link the issue it closes.
6. The maintainer will review. Please respond to feedback on the same branch.

## Code style

- **C (`src/`)**: C11, 4-space indent, no compiler warnings on the documented build.
- **JavaScript (`desktop/`)**: plain modern JS, no build-time frameworks. Keep the vehicle simulation independent of head look.
- **Luau (`vise/`)**: match the style of the VISE helper scripts it relies on.
- Comment the *why* for anything involving coordinate spaces, units or eye poses.

## Questions

Open an issue using the feature request form or start a discussion if they're enabled. Response times vary, since this is maintained by one person in their spare time.
