
# LARPCity VR

An experimental virtual reality modification for LARPCity (TARP Community Port), designed to bring a fully immersive VR experience to GTA VI using VISE and OpenXR.

## Overview

LARPCity VR aims to provide native virtual reality gameplay, allowing players to explore the open world, drive vehicles and interact with their surroundings using a VR headset.

The project is primarily being developed for the Oculus Rift S, with potential support for additional OpenXR-compatible headsets in the future.

The focus is entirely on offline free-roam gameplay. Story mode support is not planned.

## Planned Features

### Virtual Reality
- Full 6DoF head tracking
- Stereoscopic rendering
- Independent head and body movement
- Adjustable VR field of view
- Headset recentering
- Adjustable player height
- VR comfort settings

### Vehicle Gameplay
- Immersive first-person driving
- Independent head movement inside vehicles
- Ability to look around vehicle interiors
- Physical steering using motion controllers
- VR vehicle interactions

### Player Gameplay
- First-person VR exploration
- Motion controller support
- Physical weapon aiming
- VR-compatible movement
- Interactive environments
- VR-compatible menus and HUD

### Configuration
- Integrated VISE settings menu
- Adjustable tracking sensitivity
- VR enable/disable toggle
- Debugging and diagnostic tools
- Performance optimisation settings

## Development Progress

- [x] Initial project structure
- [x] OpenXR headset detection probe
- [x] Standalone stereoscopic rendering test
- [x] Initial VISE camera integration script
- [x] Parked vehicle camera logic
- [x] Simulated head tracking and recentering
- [ ] Live in-game headset tracking
- [ ] Native in-game stereoscopic rendering
- [ ] Motion controller integration
- [ ] Full VR gameplay

Completed items represent initial implementation, not verified in-game functionality.

## Compatibility

| Component | Target |
|---|---|
| Game | GTA VI |
| Community Port | LARPCity / TARP |
| Modding Framework | VISE |
| VR Runtime | OpenXR |
| Primary Headset | Oculus Rift S |
| Operating System | Windows |
| Game Mode | Offline / Free Roam |

Additional VR headsets may be supported in future releases.

## Development Roadmap

### Phase 1 — VR Foundation
Establish headset communication, camera manipulation, tracking and diagnostic tools.

### Phase 2 — VR Rendering
Implement independent eye rendering, stereoscopic vision and in-game headset output.

### Phase 3 — Vehicle Integration
Develop immersive driving, vehicle camera positioning and motion-controlled steering.

### Phase 4 — Player Integration
Implement VR movement, physical aiming, motion controls and environmental interactions.

### Phase 5 — User Interface
Develop VR-compatible menus, HUD elements, configuration options and accessibility settings.

### Phase 6 — Optimisation
Improve performance, reduce latency, resolve compatibility issues and prepare for public releases.

## Installation

Installation instructions will be provided once a playable experimental release becomes available.

No game files are provided as part of this project. Users must independently obtain any required software through lawful means.

## Dependencies

- LARPCity / TARP Community Port
- [VISE](https://github.com/letilav0/VISE)
- OpenXR Runtime
- Compatible VR headset

Third-party dependencies are subject to their respective licences and terms of use.

## Contributing

Contributions, technical research, bug reports and suggestions are welcome.

Please use the GitHub Issues section to report problems or request features.

Contributors must not upload:

- Copyrighted or proprietary game files.
- Leaked source code or development materials.
- Proprietary game assets or binaries.
- Unauthorised third-party code.
- DRM or copy protection circumvention tools.
- Links to pirated or unauthorised game downloads.

All contributions must be independently developed or appropriately licensed for redistribution.

## Project Status

This project is currently in early development.

The VR foundation and simulated camera systems are under development. Native in-game VR rendering and headset integration have not yet been verified.

Features listed in this README are subject to change and may not currently be functional.

## Legal Disclaimer

### Copyright and Intellectual Property

LARPCity VR is an unofficial, independently developed modification intended for personal, educational and experimental use.

This repository is intended to contain only independently developed modification code, appropriately licensed dependencies, configuration files, documentation and development tools.

This project does not distribute or provide:

- Original or modified GTA VI game files.
- Rockstar Games or Take-Two Interactive source code.
- Leaked or confidential development materials.
- Proprietary game binaries or executables.
- Copyrighted textures, models, maps, animations or audio.
- Copies of GTA VI or LARPCity.
- Pirated game downloads or links to such downloads.
- DRM bypasses or copy protection circumvention tools.

This project is not intended to facilitate piracy, copyright infringement or unauthorised access to proprietary software.

Users are responsible for obtaining all required software lawfully and complying with applicable laws, licence agreements and terms of service.

### Non-Affiliation

This project is not affiliated with, endorsed, sponsored, approved or authorised by Rockstar Games, Take-Two Interactive, Meta or the developers of LARPCity.

All trademarks, game names, logos and intellectual property remain the property of their respective owners.

References to third-party products are made solely for identification, compatibility and informational purposes.

### Intended Use

This modification is intended exclusively for offline, single-player and experimental gameplay.

It is not designed for:

- Online cheating.
- Multiplayer exploitation.
- Anti-cheat circumvention.
- Unauthorised access to online services.
- Software piracy.
- DRM circumvention.

### Copyright Concerns

The maintainers of this project respect the intellectual property rights of third parties.

If you are a rights holder and believe that any material within this repository infringes your intellectual property rights, please contact the repository maintainer so that the concern can be reviewed and addressed promptly.

### Limitation of Liability

This software is provided "as is", without warranty of any kind, express or implied.

To the extent permitted by applicable law, the developers and contributors accept no liability for damages, data loss, software instability, account restrictions or other consequences arising from the use of this project.

Users install and use this modification at their own risk.
