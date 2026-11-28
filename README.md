# UniEmu

A Windows 11 desktop game-console launcher with a PlayStation 5–inspired dashboard, built in pure Rust with Slint.

> **Disclaimer:** UniEmu is strictly a game launcher/frontend. It does **not** bundle any emulators, firmware, BIOS, encryption keys, or games. It launches external emulators installed by the user.

## Workspace Layout

```text
uniemu/
  Cargo.toml
  crates/
    emu-core/   # EmulatorCore trait, Console enum, Game, Registry, ExternalCore
    library/    # SQLite game library, folder scanner, playtime & last-played tracking
    settings/   # JSON settings (emulator paths, game folders, controller options)
    launcher/   # Slint desktop UI, artwork generator, gilrs gamepad bridge
```

## Features

- **PS5-style Home Dashboard**: Animated 190px selected tile with soft blue glow, dynamic blurred cover backdrop, live clock, glass info cards, and dock row.
- **Folder Scanner & SQLite Library**: Detects `.iso`, `.pkg`, `.xex`, `.elf`, `.bin`, guesses console from folder/extension, and tracks `last_played` and total playtime.
- **Emulators & Settings**: Browse for external emulator executables (`shadPS4`, `Xenia`, etc.), manage ROM folders, and persist everything to `settings.json`.
- **Full Library View**: Filter by console (`PS5`, `PS4`, `Xbox Series`, `Xbox One`, `Xbox 360`), sort (`Recently Played`, `Most Played`, `A-Z`), and search.
- **Game Options & Quick Settings**: Favorite games, set per-game launch arguments, change cover art, remove from library, and toggle controller/launch options.
- **Keyboard, Mouse & Gamepad (`gilrs`)**: Arrow keys / D-pad / Left Stick to navigate, `Enter` / `A` to select, `Esc` / `B` to go back, `Tab` / `Start` for options.

## Build & Run

```powershell
# Run in debug mode
cargo run -p launcher

# Run all unit tests
cargo test --workspace

# Build optimized release binary (LTO + stripped)
cargo build --release -p launcher
```
