# Security Policy

## Supported versions

Only the latest release on `main` receives security fixes while the project is pre-1.0.

| Version | Supported |
| --- | --- |
| Latest release | ✅ |
| Older releases | ❌ |

## Reporting a vulnerability

**Please don't report security issues in public issues, pull requests or discussions.**

Use GitHub's private reporting instead:

1. Go to the [Security tab](https://github.com/Daniel-191/LARPCity-VR/security).
2. Click **Report a vulnerability**.
3. Describe the issue, the affected file or component, and steps to reproduce.

You can expect an acknowledgement within **7 days**. Once confirmed, a fix will be prepared and a security advisory published, crediting you unless you'd prefer otherwise.

## Scope

In scope:

- Code in this repository, such as the desktop prototype, Windows probe, build scripts and VISE sampler
- Scripts that could run unexpected commands or write outside their own folder
- Bundled third-party binaries being out of date with known vulnerabilities

Out of scope:

- Vulnerabilities in the game, the LarpCity runner, VISE, Meta/Oculus software or OpenXR itself. Report those to their own maintainers.
- Anything requiring proprietary game files to demonstrate. Describe it in words instead.

## For users

Only download releases from this repository's [Releases page](https://github.com/Daniel-191/LARPCity-VR/releases). Builds shared elsewhere, such as on Discord or file-hosting sites, are not official and may be tampered with.
