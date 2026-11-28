> [!NOTE]
> **[UniEmu v0.1.0](https://github.com/jojin1709/uniemu):** Pure-Rust Windows 11 & Linux console launcher built with Slint 1.9, SQLite (`rusqlite`), and `gilrs` gamepad navigation.

<div align="center">

# UniEmu

### UniEmu is a Windows 11 desktop game-console launcher with a PlayStation 5–inspired dashboard.

It unifies your PS5, PS4, Xbox Series, Xbox One, and Xbox 360 libraries into a single controller-first interface and launches each game through the right external emulator. **Pure Rust. Zero webview. Source-available.**

**Developed by JOJIN JOHN**

[![License: Source-Available](https://img.shields.io/badge/License-Source--Available-5aa2ff?style=for-the-badge)](LICENSE)
[![Made with Slint](https://img.shields.io/badge/Made%20with-Slint-2379F4?style=for-the-badge)](https://slint.dev)

<p><strong>Launch UniEmu</strong></p>

```powershell
cargo run -p launcher
```

<sub>The dashboard launches with 8 demo titles and lets you configure emulators and scan local ROM folders in seconds.</sub>

---

</div>

## Website

Visit the official UniEmu site at **[https://jojin1709.github.io/uniemu/](https://jojin1709.github.io/uniemu/)**.

![UniEmu Dashboard Preview](docs/assets/og-image.png)

> [!TIP]
> **Controller-first navigation:** Use Arrow keys, mouse, or any `gilrs`-compatible gamepad (D-pad / Left Stick to move, `A` / `Enter` to select, `B` / `Esc` to go back, `Start` / `Tab` for options).

## Table of Contents

- [Table of Contents](#table-of-contents)
- [What is UniEmu?](#what-is-uniemu)
  - [Why UniEmu Exists](#why-uniemu-exists)
  - [Why "UniEmu"?](#why-uniemu)
  - [Launcher, Not an Emulator](#launcher-not-an-emulator)
- [Quick Start](#quick-start)
  - [Prerequisites](#prerequisites)
  - [Run UniEmu](#run-uniemu)
- [Key Capabilities](#key-capabilities)
- [Architecture](#architecture)
- [Supported Consoles & Formats](#supported-consoles--formats)
- [Controls & Navigation](#controls--navigation)
- [Legal & Scope](#legal--scope)
- [License](#license)
- [Common Questions](#common-questions)
  - [Does UniEmu include emulators, BIOS, or games?](#does-uniemu-include-emulators-bios-or-games)
  - [Can native PS5 or Xbox Series cores be added later?](#can-native-ps5-or-xbox-series-cores-be-added-later)
  - [Where are my library database and settings stored?](#where-are-my-library-database-and-settings-stored)

## What is UniEmu?

UniEmu is a native desktop game-console frontend developed by **JOJIN JOHN**. Built in pure Rust with [Slint](https://slint.dev/), it delivers a smooth, glassmorphic 10-foot dashboard without Electron, Tauri, or embedded browser overhead.

<a id="why-uniemu-exists"></a>
<details>
<summary><strong>Why UniEmu Exists</strong></summary>

Modern console emulators are scattered across separate executables, CLI flags, and folder structures. UniEmu brings them together behind a cohesive PS5-style living-room UI—complete with dynamic blurred cover backdrops, playtime tracking, per-game launch arguments, and live gamepad support.

</details>

<a id="why-uniemu"></a>
<details>
<summary><strong>Why "UniEmu"?</strong></summary>

**UniEmu** stands for *Unified Emulator Launcher*—one clean interface that dispatches each title to the right emulator backend via a unified `EmulatorCore` trait.

</details>

<a id="launcher-not-an-emulator"></a>
<details>
<summary><strong>Launcher, Not an Emulator</strong></summary>

UniEmu does **not** emulate hardware itself and does **not** bundle emulators, firmware, BIOS, decryption keys, or ROMs. External emulators (such as `shadPS4` or `Xenia Canary`) run as separate OS processes configured by the user.

</details>

## Quick Start

### Prerequisites

- **Rust (stable, 2021 edition)**: `rustc` and `cargo`
- **C/C++ toolchain**: MSVC Build Tools or MinGW-w64 (WinLibs UCRT) on Windows; `gcc`/`clang` on Linux
- **External Emulators (optional at startup)**: Install your preferred emulators (e.g. `shadPS4`, `Xenia`) and point UniEmu to their executables in the **Emulators** screen.

### Run UniEmu

> [!WARNING]
> UniEmu only launches emulators and game files that you already own and have configured locally.

```powershell
# Clone the repository
git clone https://github.com/jojin1709/uniemu.git
cd uniemu

# Run the launcher
cargo run -p launcher

# Run all workspace unit tests
cargo test --workspace

# Build an optimized release binary (LTO + stripped)
cargo build --release -p launcher
```

## Key Capabilities

- **PS5-Inspired Dashboard**: Deep navy `#050a14` aesthetic, glassmorphic cards, animated 190px selected tile with soft blue glow, dynamic blurred cover backdrop, and live 20s clock.
- **SQLite Game Library**: Persistent `rusqlite` (bundled) storage tracking `last_played`, total playtime, favorites, custom cover art, and per-game launch arguments.
- **Background Folder Scanner**: Recursively detects `.iso`, `.pkg`, `.xex`, `.elf`, and `.bin` files, guesses the console from folder names or extensions, and cleans titles automatically.
- **Emulators & Settings**: Browse for emulator executables via native `rfd` file dialogs and persist configuration to `settings.json`.
- **Full Library View**: Filter by console (`PS5`, `PS4`, `Xbox Series`, `Xbox One`, `Xbox 360`), sort (`Recently Played`, `Most Played`, `A-Z`), and search in real time.
- **Game Options & Quick Settings**: Toggle favorites, edit per-game CLI flags, change cover art, remove titles, or open the slide-in Quick Settings drawer.
- **Live Gamepad Support**: Background `gilrs` thread detects controllers live and maps D-pad, Left Stick, Confirm, Back, and Options buttons.

## Architecture

UniEmu is organized as a modular 4-crate Cargo workspace with a trait-based core registry so future native cores can plug in alongside external process runners:

```mermaid
flowchart TD
    UI["launcher (Slint UI + gilrs + artwork)"] --> REG["emu-core (EmulatorCore trait & Registry)"]
    UI --> LIB["library (SQLite DB + Folder Scanner)"]
    UI --> SET["settings (settings.json persistence)"]
    SET --> REG
    REG --> EXT["ExternalCore (shadPS4, Xenia, ...)"]
    REG -. "Future" .-> NAT["Native PS5 / Xbox Series Cores"]
```

| Crate | Responsibility |
| --- | --- |
| [`crates/emu-core`](crates/emu-core) | `EmulatorCore` trait, `Console` enum, `Game` struct, `Registry`, and `ExternalCore` (`{game}` arg substitution). |
| [`crates/library`](crates/library) | SQLite (`rusqlite`) persistence, recursive ROM folder scanner, `last_played` and playtime tracking. |
| [`crates/settings`](crates/settings) | JSON `settings.json` persistence for emulator paths, game folders, and controller options. |
| [`crates/launcher`](crates/launcher) | Slint 1.9 desktop UI, procedural/blurred cover artwork, `gilrs` gamepad bridge, and process monitor. |

## Supported Consoles & Formats

| Console | Badge | Detected Extensions |
| --- | --- | --- |
| PlayStation 5 | `PS5` | `.elf`, `.bin`, `.pkg` (or `PS5` folder) |
| PlayStation 4 | `PS4` | `.pkg`, `.bin` (or `PS4` folder) |
| Xbox Series X\|S | `Xbox Series` | `.iso`, `.bin` (or `Xbox Series` folder) |
| Xbox One | `Xbox One` | `.iso`, `.bin` (or `Xbox One` folder) |
| Xbox 360 | `Xbox 360` | `.xex`, `.iso` (or `Xbox 360` folder) |

## Controls & Navigation

| Action | Keyboard | Gamepad (`gilrs`) | Mouse |
| --- | --- | --- | --- |
| Move / Scroll | Arrow Keys | D-Pad / Left Stick | Hover / Click |
| Select / Play | `Enter` / `Space` | `A` / Cross | Click selected tile or Play |
| Back / Close | `Esc` / `Backspace` | `B` / Circle | Click Back / Backdrop |
| Game Options | `Tab` | `Start` / Options | Click `...` button |

## Legal & Scope

UniEmu is an independent frontend launcher. It is not affiliated with, endorsed by, or sponsored by Sony Interactive Entertainment or Microsoft Corporation. Console names appear strictly as plain-text compatibility badges.

> [!NOTE]
> **PS5 & Xbox Series emulation:** PlayStation 5 emulation is experimental and very early—only a small number of games run. Xbox Series emulation is not yet generally usable.

## License & Project Policies

- **License**: Source-available under the [UniEmu Source-Available License v1.0](LICENSE) — *You may use it. You may not copy it.*
- **Code of Conduct**: [CODE_OF_CONDUCT.md](CODE_OF_CONDUCT.md)
- **Contributing**: [CONTRIBUTING.md](CONTRIBUTING.md)
- **Security Policy**: [SECURITY.md](SECURITY.md)
- **Privacy Policy**: [PRIVACY.md](PRIVACY.md)
- **Third-Party Notices & Slint Attribution**: [THIRD_PARTY_NOTICES.md](THIRD_PARTY_NOTICES.md)
- **Changelog**: [CHANGELOG.md](CHANGELOG.md)

UniEmu uses **Slint** under the Slint Royalty-free Desktop, Mobile, and Web Applications License — Made with [Slint](https://slint.dev).

## Common Questions

### Does UniEmu include emulators, BIOS, or games?

No. UniEmu is strictly a launcher. You configure paths to emulators you install yourself and point the scanner at your own legally obtained game backups.

### Can native PS5 or Xbox Series cores be added later?

Yes. Every backend implements the `EmulatorCore` trait in `emu-core`, so native dynamic-library cores can be registered in `Registry` without changing the UI or library layers.

### Where are my library database and settings stored?

On Windows, UniEmu stores `library.db` and `settings.json` in `%APPDATA%\UniEmu`. On Linux, it uses `$XDG_DATA_HOME/uniemu` (or `~/.local/share/uniemu`).

---

<div align="center">

**Developed by JOJIN JOHN**

[LinkedIn](https://www.linkedin.com/in/jojin-john/) · [jojinn1709@gmail.com](mailto:jojinn1709@gmail.com)

</div>
