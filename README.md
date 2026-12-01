<p align="left">
  <img src="docs/assets/logo.svg" alt="UniEmu" width="48" height="48" align="left" />
</p>

# UniEmu

**Every console, on your PC.** A native Windows 10/11 game-console launcher with a PlayStation 5–inspired dashboard, built in pure Rust with Slint.

[![Website](https://img.shields.io/badge/Website-jojin1709.github.io%2Funiemu-214fc4?style=flat-square)](https://jojin1709.github.io/uniemu/)
[![Latest Release](https://img.shields.io/github/v/release/jojin1709/uniemu?style=flat-square&color=5aa2ff)](https://github.com/jojin1709/uniemu/releases/latest)
[![License: Source-Available](https://img.shields.io/badge/License-Source--Available-30363d?style=flat-square)](LICENSE)
[![Made with Slint](https://img.shields.io/badge/Made%20with-Slint-2379F4?style=flat-square)](https://slint.dev)

**[Website](https://jojin1709.github.io/uniemu/) · [Store](https://jojin1709.github.io/uniemu/store/) · [Download](https://github.com/jojin1709/uniemu/releases/latest) · [Changelog](CHANGELOG.md) · [Issues](https://github.com/jojin1709/uniemu/issues)**

<br />

<img src="docs/assets/screens/home.png" alt="UniEmu Home Dashboard" width="100%" />

---

## Overview

UniEmu puts your **PS4, PS5, Xbox 360, Xbox One, and Xbox Series** game libraries into one controller-first desktop interface and launches each title through the external emulator you configure.

- **Pure Rust & Slint UI** — Compiled native desktop binary with zero webview, zero accounts, and zero telemetry, featuring smooth PS5-style transitions and procedural `rodio` UI sound effects.
- **SQLite Library & Folder Scanner** — Recursively detects `.iso`, `.pkg`, `.xex`, `.elf`, `.bin`+`.cue`, and unpacked `eboot.bin` / `default.xex` folders, extracts `param.sfo` / `param.json` titles and `icon0.png` cover art, and tracks `last_played` and total playtime.
- **One-Click Emulators & UniEmu Store** — Download and update `shadPS4`, `KytyPS5`, and `Xenia Canary` with live `%` progress bars, plus quick links to legal open-source homebrew SDKs (`OpenOrbis`, `LibOrbisPkg`, `LibXenon`).
- **In-App `.pkg` & Archive Extractors** — Unpack PS4 `.pkg` files (`LibOrbisPkg` / `PkgTool` with full `sce_sys/` metadata) and password-protected `.rar` / `.7z` / `.zip` archives right inside UniEmu.
- **Gamepad-First Navigation & Controls Guide** — Live `gilrs` controller polling, full keyboard (`F11` fullscreen) and mouse support, built-in `shadPS4` keyboard reference, **Stop Game** process-tree cleanup, and **Open Save / Game Folder**.
- **System Diagnostics & Auto-Updater** — Inspect CPU, GPU, RAM, and Vulkan readiness, and install new GitHub releases in-app with live download progress.
- **Local-Only Storage** — Settings (`settings.json`) and library data (`library.db`) stay on your machine in `%LOCALAPPDATA%\UniEmu`.

> [!NOTE]
> UniEmu is strictly a **launcher/frontend**, not an emulator. It does **not** include emulators, firmware, BIOS, decryption keys, or games.

---

## Screenshots

| Home Dashboard | Game Library |
| :---: | :---: |
| <img src="docs/assets/screens/home.png" alt="Home Dashboard" width="100%" /> | <img src="docs/assets/screens/library.png" alt="Game Library" width="100%" /> |
| **Emulators & Folders** | **Game Options** |
| <img src="docs/assets/screens/emulators.png" alt="Emulators Screen" width="100%" /> | <img src="docs/assets/screens/options.png" alt="Game Options Overlay" width="100%" /> |

---

## Supported Consoles

| Console | External Emulator | Status | Notes |
| --- | --- | --- | --- |
| **PS4** | `shadPS4` | Works for many games | Uses unpacked folders (`eboot.bin` + `sce_sys/`) or in-app `.pkg` extraction; PSVR/online PSN apps not supported by `shadPS4`. |
| **PS5** | `SharpEmu`, `KytyPS5` | Experimental | Only a small number of games run; expect crashes and missing features. |
| **Xbox 360** | `Xenia` / `Xenia Canary` | Works for many games | Supports `.xex` and `.iso` backups. |
| **Xbox One** | None usable yet | Waiting | UniEmu can launch any custom emulator you configure once one exists. |
| **Xbox Series X\|S** | None usable yet | Waiting | UniEmu can launch any custom emulator you configure once one exists. |

---

## Download & Install

1. Download **`UniEmu-Setup.exe`** (Windows installer) or **`UniEmu-portable.zip`** (portable) from **[GitHub Releases](https://github.com/jojin1709/uniemu/releases/latest)**.
2. Run `UniEmu-Setup.exe` (if Windows SmartScreen prompts for new unsigned apps, click **More info → Run anyway**).
3. Launch **UniEmu**, add your game folders and external emulator executables, and press **Play**.

> **System Requirements:** Windows 10 or 11 (64-bit), plus a Vulkan-capable GPU for external emulators.

---

## Architecture

```mermaid
flowchart LR
    UI["launcher (Slint + gilrs)"] --> REG["emu-core (EmulatorCore + Registry)"]
    UI --> LIB["library (SQLite + Scanner)"]
    UI --> SET["settings (settings.json)"]
    SET --> REG
    REG --> EXT["ExternalCore (shadPS4, Xenia, ...)"]
    REG -. "Future" .-> NAT["Native Cores"]
```

| Crate | Responsibility |
| --- | --- |
| [`crates/emu-core`](crates/emu-core) | `EmulatorCore` trait, `Console`, `Game`, `Compatibility`, `Registry`, and `ExternalCore` (`{game}` arg substitution). |
| [`crates/library`](crates/library) | Embedded SQLite (`rusqlite`) library, background folder scanner, playtime & `last_played` tracking. |
| [`crates/settings`](crates/settings) | JSON `settings.json` persistence for emulator paths, game folders, controller options, and window state. |
| [`crates/launcher`](crates/launcher) | Slint desktop UI, deterministic/blurred cover art, `gilrs` gamepad bridge, and process monitor. |

---

## Controls

| Action | Keyboard | Gamepad (`gilrs`) | Mouse |
| --- | --- | --- | --- |
| Move / Scroll | Arrow Keys | D-Pad / Left Stick | Hover / Click |
| Select / Play | `Enter` / `Space` | `A` / Cross | Click selected tile or Play |
| Back / Close | `Esc` / `Backspace` | `B` / Circle | Click Back / Backdrop |
| Game Options | `Tab` | `Start` / Options | Click `...` button |
| Fullscreen | `F11` | — | Window maximize |

---

## License & Policies

UniEmu is **source-available** under the **[UniEmu Source-Available License v1.0](LICENSE)** (*You may use it. You may not copy it.*).  
UniEmu uses **Slint** under the Slint Royalty-free Desktop, Mobile, and Web Applications License — Made with [Slint](https://slint.dev).

- [LICENSE](LICENSE) · [THIRD_PARTY_NOTICES.md](THIRD_PARTY_NOTICES.md) · [PRIVACY.md](PRIVACY.md) · [SECURITY.md](SECURITY.md) · [CONTRIBUTING.md](CONTRIBUTING.md) · [CODE_OF_CONDUCT.md](CODE_OF_CONDUCT.md) · [CHANGELOG.md](CHANGELOG.md)

---

**Developed by JOJIN JOHN** · [LinkedIn](https://www.linkedin.com/in/jojin-john/) · [jojinn1709@gmail.com](mailto:jojinn1709@gmail.com)  
<sub>UniEmu is an independent project and is not affiliated with or endorsed by Sony Interactive Entertainment or Microsoft Corporation.</sub>
