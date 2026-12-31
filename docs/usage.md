# Usage

## Location and characters

The app reads your location from EVE's Local chat log, which the game writes as you arrive in
a system. It looks for the `Chatlogs` folder in Documents, OneDrive, the macOS client's folder
and Steam's Proton prefix. If yours is elsewhere, set it in the settings.

With several characters logged in, the app follows the one whose client is in front, or was
last. Where it cannot tell (it can on Windows and Hyprland), it follows the one who moved
last. You can also choose a single character to track.

On a map with several tabs, the app works on the tab that draws your current system. A tab you
pick yourself is kept until you move.

## Scans

Copy the probe scanner's results and paste them with the shortcut. Localized clients are
supported. The system has to be on the map.

A paste never deletes anything. Signatures the scan no longer sees are marked, and Delete
missing removes them.

## Jumps

When you leave a system on the map, the overlay numbers the signatures you could have jumped
through, likeliest first. Press the number, or click it, and the app adds the system, connects
it and links the signature. One undo on the map takes all of it back.

- 0 maps the jump without a signature.
- With no signature to choose from, the jump is mapped right away.
- Gate jumps, ignored systems and holes that are already mapped are skipped.
- The bookmark for the way back is copied to the clipboard.

The hole shortcuts apply to the last hole you jumped and copy its updated bookmark.

While the app tracks a character, the website leaves that character's jumps to it.

## Destinations

Type a system or station and press Enter to set it as the in-game destination. `home` finds the
shortest way to the map's home system and sets the system where that route leaves the gates.
This needs the waypoint scope, which you grant on the website.

| Keys | Action |
| --- | --- |
| Enter | Set the destination |
| Ctrl+Enter | Add a waypoint |
| Shift+Enter | More: everyone online, zKillboard, Dotlan, Anoik.is |
| Tab | Switch character |

## zKillboard

Search for pilots, corporations, alliances, ships, systems and stations. Enter adds the
selection as a filter, so you can combine several, and Enter on an empty field opens the page.

| Input | Effect |
| --- | --- |
| Shift+Enter | Add the selection and open the page |
| `losses`, `kills`, `solo` | Filter the page, also with Alt+L, Alt+K and Alt+S |
| `/ship`, `/system`, `/station`, `/pilot`, `/corp`, `/alliance` | Search only that kind |
| Alt+F or `fittings` | Show the fittings of the losses on that page |
| Backspace on an empty field | Remove the last filter |
| Ctrl+Backspace on an empty field (Option+Backspace on macOS) | Remove all filters |

Close the search and the same shortcut brings it back as you left it, with the name selected so
you can type another. A destination search starts over once you have picked one.

Finding someone by part of their name needs the search scope. Without it, type the full name.

## Reading a pilot off the screen

Draw a box around one row of the overview, the selected item, a target or the directional scan.
If the ship is next to the name, the app shows the fittings that pilot lost in it, otherwise
the pilot on zKillboard. The text is recognized on your computer, and only possible names are
sent to EVE to check that they exist.

macOS asks for the Screen Recording permission once. Hyprland needs `slurp` and `grim`.

## Window and settings

Closing the window keeps the app running in the tray. Quit from the tray menu. Without a tray,
closing the window quits the app.

The gear in the overlay opens its quick settings: character, map, tab, bookmarks and
appearance. All settings are stored in `wormholesystems/desktop.toml` in your system's config
folder.

## Linux

Global shortcuts use X11. On Wayland they only fire while an X11 window has focus, which EVE
under Proton is. To use them everywhere, bind a key in your compositor to:

```sh
wormholesystems --run <action>
```

Actions: `paste_scan`, `delete_missing`, `toggle_overlay`, `set_alias`, `destination`, `zkill`,
`fits`, `read_pilot`, `copy_bookmark`, `mass_reduced`, `mass_critical`, `mass_stable`, `eol`,
`life_stable`.

The tray icon needs StatusNotifier support (KDE, Waybar, or GNOME with the AppIndicator
extension). GNOME has no layer shell, so the overlay is a regular pop-up window there.
