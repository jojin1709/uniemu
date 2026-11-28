# Changelog

All notable changes to **UniEmu** will be documented in this file.

The format is based on [Keep a Changelog](https://keepachangelog.com/en/1.1.0/),
and this project adheres to [Semantic Versioning](https://semver.org/spec/v2.0.0.html).

## [0.1.0] - 2026-11-28

### Added
- **Core (`emu-core`)**: `EmulatorCore` trait, `Console` enum (`Ps4`, `Ps5`, `Xbox360`, `XboxOne`, `XboxSeries`), `Game`, `Registry`, and `ExternalCore` with `{game}` placeholder substitution.
- **Home Dashboard (`launcher`)**: PlayStation 5–inspired Slint UI with animated 190px selected tile, dynamic blurred artwork backdrop, live 20s clock, glass info cards, and dock row.
- **Library & Scanner (`library`)**: Embedded SQLite (`rusqlite`) persistence, background folder scanner (`.iso`, `.pkg`, `.xex`, `.elf`, `.bin`), console detection, and `last_played` / playtime tracking.
- **Emulators & Settings (`settings`)**: JSON `settings.json` persistence, native `rfd` file/folder pickers, and missing-emulator dialog.
- **Full Library, Overlays & Quick Settings**: Console filters, sorting (`Recently Played`, `Most Played`, `A-Z`), search, favorite toggle, per-game launch args, custom cover art, and slide-in quick settings.
- **Gamepad Support**: Live `gilrs` controller detection and navigation (D-pad, Left Stick, Confirm, Back, Options).
- **Windows Release Pipeline**: Static CRT build, `winresource` app icon, Inno Setup installer (`UniEmu-Setup.exe`), portable archive (`UniEmu-portable.zip`), and GitHub Actions workflows.
