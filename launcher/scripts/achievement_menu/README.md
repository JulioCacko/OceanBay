# OceanBay achievement menu

This optional Windows build adapts [SumoNoir Achievements v3.2.0](https://github.com/Sumo1433/SumoNoir-Achievements/releases/tag/v3.2.0).
It uses the source at commit `71be7ad933369174cb73142eabab5e5057b38d83`.
Build from a trusted checkout with Git, Python 3.12+, Rust and the Windows SDK.

```powershell
python launcher/scripts/achievement_menu/build.py C:/src/SumoNoir-Achievements C:/private/menu-output
```

The script exports a temporary copy, applies the OceanBay changes, embeds
the project's 54 corresponding icons and supplied WAV, runs the library tests
and builds the optional DLL. Keep the MIT license and notice with the output.
Third-party artwork and text have separate rights. Use this build for local
testing only.

The engine's existing mod loader reads `OceanBayAchievements.dll` from
`%LOCALAPPDATA%/OceanBay/mods` when it is listed in `OCEANBAY_MODS`.
The launcher supplies `OCEANBAY_DATA_DIR`. The menu needs that absolute
profile root. Its settings live under `7952987A/achievement-menu`.

**Ctrl+Shift+A** opens the menu. OceanBay reserves F11 for fullscreen.
The controller shortcut is LB+RB+Down. The menu retains the three themes,
recent unlocks, filters, settings, 100% checklist and test notification.
The game may also receive navigation input. Pause before opening the list.

OceanBay handles real unlocks, pictures, gamerscore and audio. The optional
menu reads the same profile ledger. The upstream network interception,
input hooks, automatic migration, reset and restore paths are excluded.
Sample notifications use the supplied WAV and respect the launcher mute.
The menu's volume and theme affect its own previews. They do not change
the engine's real notifications. Existing save files remain authoritative.
