# VIC-20 desktop emulation settings

GameBaseBox reads each VIC-20 game's PAL/NTSC and true-drive fields, plus supported
GEMUS instructions for memory expansion and cartridge load addresses. Numeric and
legacy letter region codes are supported. Games marked compatible with both regions
prefer PAL; unknown regions keep the emulator default. Existing imported databases
are upgraded automatically without another import.

## Overrides

Open **Settings → Commodore VIC-20 Platform Paths** for global defaults. On a game's
detail screen, choose **Emulation settings** for per-game overrides and the effective
value/source of each setting. Changes there save automatically. **Reset overrides**
restores inheritance for that game.

Each setting is resolved independently in this order:

1. Per-game override
2. Global override
3. Supported GEMUS instruction
4. Database field
5. Default (`unexpanded` for memory, emulator default for region)

Region, memory expansion (`none`, `3k`, `8k`, `16k`, `24k`, `32k / all`), true-drive
emulation, and virtual device traps can be overridden. Overrides are stored with app
preferences separately from imported GameBase data, so database reimports preserve
them. These controls affect desktop VICE (`xvic`) and RetroArch's `vice_xvic` core,
not embedded play or other platforms.

## VICE versions

GameBaseBox inspects the selected `xvic` executable's `-help` output rather than
guessing switches from the operating system. Legacy global drive/virtual-device
switches, per-drive switches, and newer trap-device switches are translated to the
advertised equivalents. **Check VICE compatibility** reports the version and detected
switch styles. Select the actual `xvic` executable, its installation folder, or its
macOS `.app` bundle.

Unexpanded games explicitly pass `-memory none` (and `+cart` when supported) so saved
VICE preferences do not interfere with subsequent launches.

## GEMUS memory and cartridges

Supported VIC-20 GEMUS instructions:

- `memory=3k|8k|16k|24k|32k` and block lists (`memory=1,5`, `memory=3,5`, `memory=5`)
- `xram=off` (forces `-memory none`)
- Single cartridges: `cart=2000|4000|6000|a000|b000|mega` (attached with `-cart2`/`-cart4`/`-cart6`/`-cartA`/`-cartB`/`-cartmega` without `-autostart`)
- Multi-part cartridges: `cart2000=<name>`, `cart4000=<name>`, `cart6000=<name>`, `carta000=<name>`, `cartb000=<name>`
- `ram=<0-255>` (maps to `-raminitstartvalue` when supported by `xvic`)
- `vtde=yes/no`, `vyde=yes/no`, and `msg=<text>`

Unknown GEMUS instructions are reported as non-fatal launch warnings rather than
passed to the emulator.

## RetroArch preferences

GameBaseBox generates temporary launch configuration and core-options files for
`VICE xvic` (`vice_vic20_model`, `vice_vic20_memory_expansions`,
`vice_drive_true_emulation`, `vice_virtual_device_traps`) without rewriting your
original files. Address-mapped cartridges and custom memory block lists generate a
temporary `.cmd` file for the libretro VICE core.
