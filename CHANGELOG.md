# Changelog

All notable changes to **UniEmu** will be documented in this file.

The format is based on [Keep a Changelog](https://keepachangelog.com/en/1.1.0/),
and this project adheres to [Semantic Versioning](https://semver.org/spec/v2.0.0.html).

## [0.2.0] - 2026-11-30

### Added
- **PS5-Style UI Animations**: Added `180ms` ease-out-cubic tile expansion/glow transitions on the game carousel, `280ms` ease-in-out crossfade on the full-screen backdrop artwork, and smooth title transitions.
- **Procedural Console UI Sound Effects (`rodio`)**: Synthesizes low-volume `play_move`, `play_confirm`, and `play_back` glass/chime tones in memory with a **UI Sound Effects** toggle (`ui_sounds`) in Quick Settings.

### Changed
- **Clean First-Run Library**: Removed the 8 pre-seeded demo games so fresh installs start with `0` games and a clean onboarding prompt.

## [0.1.3] - 2026-11-30

### Added
- **One-Click Emulator Downloads & Updates**: Download **shadPS4**, **KytyPS5**, and **Xenia Canary** directly from official GitHub Releases into `%LOCALAPPDATA%\UniEmu\emulators\`, track installed release tags, and show **Update** or **Latest** status on each card.
- **Direct Emulator Launch (`Open`)**: Launch installed emulators directly from **Emulators & Folders** without selecting a game (`-b` Big Picture mode passed automatically for `shadPS4`).
- **In-App GitHub Auto-Updater**: Checks GitHub Releases for newer UniEmu versions and offers one-click **Download & Install** for `UniEmu-Setup.exe`.
- **System Diagnostics & About Redesign**: 2-column dashboard with CPU, GPU, RAM, `vulkan-1.dll`, and active controller checks, **Open Data Folder** / **Reset App Data (Keep Games)** maintenance controls, credits, and **Jojin John** developer links (LinkedIn, GitHub, Website, Email).
- **PS5 DualSense / HID + PC Keyboard Detection**: Detects `gilrs` gamepads, Windows HID controllers (`VID_054C` PS5 DualSense / PS4 DualShock 4), and defaults cleanly to **PC Keyboard**.
- **Unpacked Folder Scanning & `.pkg` Cover Extraction**: Detects unpacked `eboot.bin` (`sce_sys/param.json`, `param.sfo`, `icon0.png`, `pic1.png`) and `default.xex` folders, extracts embedded PNGs from `.pkg` files, and adds **Refresh Cover** in Game Options.
- **Built-In Game & Homebrew Guide**: Explains supported PS4, PS5, and Xbox 360 folder layouts with links to `OpenOrbis` and `LibXenon`.
- **Uninstaller Cleanup Prompt**: Inno Setup asks whether to remove `%LOCALAPPDATA%\UniEmu` on uninstall while never touching personal game/ROM folders.

### Fixed
- Skipped `target`, `.git`, `node_modules`, `AppData`, and `__MACOSX` during scans; ignored standalone `.bin` files without a matching `.cue`; validated `EI_OSABI == 0x09` for PS4 `.elf` files; auto-pruned stale invalid DB entries.
- Persisted removed game paths in SQLite `ignored_paths` so rescans do not re-add them, and added **Clear All Games**.
- Fixed `GameOptionsOverlay` vertical spacing, `HomeScreen` alignment/icon centering, `F11` fullscreen key-repeat flicker, and strict `"video game"` verification for online cover lookups.

## [0.1.2] - 2026-11-29

### Added
- Dedicated **KytyPS5** (`Experimental`) slot separated from **shadPS4** (`PS4`), plus per-emulator CLI argument editor and presets in **Emulators & Folders**.
- **Dual-Bridge Pad** Windows `.ico` icon, Inno Setup installer wizard artwork, and updated `LICENSE` governing law (`Kerala, India`).

### Fixed
- Removed placeholder/demo home cards and empty `Store`/`Downloads` clutter so every visible dashboard control is functional.

## [0.1.1] - 2026-11-29

### Added
- GitHub Pages landing site (`docs/`), interactive demo switcher, and live GitHub Releases asset fetch.
- Automated Windows release packaging (`UniEmu-Setup.exe` + `UniEmu-portable.zip`) via GitHub Actions.

## [0.1.0] - 2026-11-28

### Added
- **Core (`emu-core`)**: `EmulatorCore` trait, `Console` enum (`Ps4`, `Ps5`, `Xbox360`, `XboxOne`, `XboxSeries`), `Game`, `Registry`, and `ExternalCore` with `{game}` placeholder substitution.
- **Home Dashboard (`launcher`)**: PlayStation 5–inspired Slint UI with animated 190px selected tile, dynamic blurred artwork backdrop, live 20s clock, glass info cards, and dock row.
- **Library & Scanner (`library`)**: Embedded SQLite (`rusqlite`) persistence, background folder scanner (`.iso`, `.pkg`, `.xex`, `.elf`, `.bin`), console detection, and `last_played` / playtime tracking.
- **Emulators & Settings (`settings`)**: JSON `settings.json` persistence, native `rfd` file/folder pickers, and missing-emulator dialog.
- **Full Library, Overlays & Quick Settings**: Console filters, sorting (`Recently Played`, `Most Played`, `A-Z`), search, favorite toggle, per-game launch args, custom cover art, and slide-in quick settings.
- **Gamepad Support**: Live `gilrs` controller detection and navigation (D-pad, Left Stick, Confirm, Back, Options).
- **Windows Release Pipeline**: Static CRT build, `winresource` app icon, Inno Setup installer (`UniEmu-Setup.exe`), portable archive (`UniEmu-portable.zip`), and GitHub Actions workflows.
