# GBBox 0.7.4

This patch release fixes Commodore VIC-20 launching in VICE and RetroArch across
macOS, Windows, and Linux (issue #11), brings VIC-20 emulation settings to parity
with C64, and fixes numeric PAL/NTSC region decoding across all four VICE platforms.

## Fixes

- **VIC-20 PAL/NTSC region detection.** Existing VIC-20, C128, and PET databases now
  decode numeric `V_PalNTSC` codes automatically on first start (schema version 3, no
  reimport needed) instead of falling back to `-ntsc`. Non-VICE platforms are
  unchanged.
- **VIC-20 memory expansions.** GameBase VIC-20 `GEMUS` memory settings (`3k`, `8k`,
  `16k`, `24k`, `32k` → `-memory all`, custom block lists `1,5`/`3,5`/`5`, and
  `xram=off`) are now passed to `xvic` and RetroArch's `vice_xvic` core. Unexpanded
  games explicitly pass `-memory none` so saved VICE preferences do not interfere.
- **VIC-20 single and multi-part cartridges.** Single-ROM (`cart=a000`, `cart=mega`,
  etc.) and two-part cartridges (`cart2000=`/`cart6000=` + `carta000=`) now attach
  using `-cart2`/`-cart4`/`-cart6`/`-cartA`/`-cartB`/`-cartmega` instead of
  `-autostart` or disk fliplists. Added `.d81`, `.rom`, and `.b0` to VIC-20 launch
  extensions.
- **VICE version compatibility for `xvic`.** Standalone VIC-20 launches now probe
  `xvic -help` and adapt drive and virtual-device switches automatically across
  macOS `.app` bundles, Windows, and Linux builds, matching C64.

## New

- **VIC-20 emulation settings and overrides.** Added global defaults, **Check VICE
  compatibility**, and optional RetroArch config selection under **Settings →
  Commodore VIC-20 Platform Paths**, plus per-game **Emulation settings** on VIC-20
  detail views showing effective values, sources, and cartridge mappings. See
  [VIC-20 emulation settings](docs/VIC20_EMULATION.md).

## Security & Dependencies

- Updated `next` and `eslint-config-next` to `16.5.1` to resolve reported Next.js
  security advisories.

## Upgrade and rollback

Quit GBBox and emulators before upgrading, and keep a backup of your application
profile and database. No database reimport is required; `GameView` upgrades
automatically on first start. To roll back, reinstall 0.7.3.

Distribution filenames remain `GBBox-Windows-x64-Setup.exe`, `GBBox-Linux.AppImage`,
and `GBBox-macOS.dmg`. Bundle builds generate SHA-256 checksums for verification.
