# WormholeSystems Desktop

The desktop companion to [WormholeSystems](https://github.com/wormholesystems/wormholesystems),
the wormhole mapper for EVE Online. It maps your scans and jumps from keyboard shortcuts and
shows the current system's signatures in an overlay above the game.

[Download](https://github.com/wormholesystems/desktop/releases/latest) ·
[Usage](docs/usage.md) ·
[Development](docs/development.md) ·
[Discord](https://discord.gg/rpfWCzVJS7)

<img src=".github/assets/overlay.webp" alt="The overlay above the game, showing a system's signatures after a paste and a jump" width="100%">

## Features

- Paste a probe scan onto the map and remove the signatures that are gone
- Map a jump by picking its signature, with the return bookmark copied for you
- Mark the last hole as reduced, critical or end of life
- Set in-game destinations, including the shortest way home through the chain
- Search zKillboard and a pilot's lost fittings, or read a pilot's name off the screen

## Installation

| Platform | Download |
| --- | --- |
| Windows | `setup.exe`, or the portable zip |
| macOS | `.dmg` for Apple silicon (`arm64`) or Intel (`x86_64`) |
| Linux | `.AppImage`, or the `.tar.gz` |

The installed versions and the AppImage update themselves. The app is not code-signed, so
Windows and macOS ask for confirmation on the first start:

- Windows: More info, then Run anyway
- macOS: System Settings, Privacy & Security, Open Anyway

## Getting started

1. Create a token on the website under Settings, Tokens, and sign in with it.
2. Keep "Log Chat to File" enabled in EVE's chat settings. The app reads your location from
   the Local chat log.
3. Copy the probe scanner's results in the game and press Ctrl+Alt+V.

## Shortcuts

All of them can be changed in the settings.

| Keys | Action |
| --- | --- |
| Ctrl+Alt+V | Paste the scan |
| Ctrl+Alt+D | Delete the signatures the scan no longer sees |
| Ctrl+Alt+1 to 9 | Pick the signature you jumped through (0 for an unscanned hole) |
| Ctrl+Alt+R / C / E | Mark the hole reduced, critical or end of life |
| Ctrl+Alt+B | Copy the bookmark again |
| Ctrl+Alt+A | Name the current system |
| Ctrl+Alt+F | Search for a destination |
| Ctrl+Alt+Z | Search zKillboard |
| Ctrl+Alt+T | Search for a pilot's fittings |
| Ctrl+Alt+S | Look up a pilot on the screen |
| Ctrl+Alt+O | Show or hide the overlay |

On Wayland, shortcuts only fire while an X11 window such as EVE has focus. See
[Linux](docs/usage.md#linux) for binding them in the compositor.

## License

MIT, see [LICENSE](LICENSE). EVE Online and all related materials are the property of CCP hf.
