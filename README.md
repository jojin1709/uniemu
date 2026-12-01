<p align="center">
  <img src="docs/assets/logo.svg" width="120" height="120" alt="UniEmu Logo" />
</p>

<h1 align="center">UniEmu</h1>

<p align="center"><em>Every console, on your PC.</em></p>

<p align="center"><em>A native Windows 10/11 game-console launcher with a PlayStation 5–inspired dashboard, built in pure Rust &amp; Slint.</em></p>

<p align="center">
  <a href="https://jojin1709.github.io/uniemu/"><img src="https://img.shields.io/badge/Website-jojin1709.github.io%2Funiemu-214fc4?style=flat-square" alt="Website"></a>
  <a href="https://github.com/jojin1709/uniemu/releases/latest"><img src="https://img.shields.io/github/v/release/jojin1709/uniemu?style=flat-square&color=5aa2ff" alt="Latest Release"></a>
  <a href="https://github.com/jojin1709/uniemu/actions/workflows/release.yml"><img src="https://img.shields.io/github/actions/workflow/status/jojin1709/uniemu/release.yml?branch=main&style=flat-square&label=build" alt="Build"></a>
  <a href="LICENSE"><img src="https://img.shields.io/badge/License-Source--Available-30363d?style=flat-square" alt="License"></a>
  <a href="https://slint.dev"><img src="https://img.shields.io/badge/Made%20with-Slint-2379F4?style=flat-square" alt="Made with Slint"></a>
  <br>
  <a href="https://github.com/jojin1709/uniemu"><img src="https://img.shields.io/github/stars/jojin1709/uniemu?style=social" alt="GitHub stars"></a>
  <a href="https://github.com/sponsors/jojin1709"><img src="https://img.shields.io/github/sponsors/jojin1709?style=social&label=Sponsor" alt="GitHub Sponsors"></a>
</p>

<p align="center">Pure Rust + Slint · Zero Electron overhead · PS4, PS5 &amp; Xbox 360 · Local-only SQLite library</p>

<p align="center">
  <a href="https://jojin1709.github.io/uniemu/">Website</a> ·
  <a href="https://jojin1709.github.io/uniemu/store/">Store</a> ·
  <a href="https://github.com/jojin1709/uniemu/releases/latest">Download</a> ·
  <a href="CHANGELOG.md">Changelog</a> ·
  <a href="https://github.com/jojin1709/uniemu/issues">Issues</a>
</p>

<p align="center">Made in India 🇮🇳 by <a href="https://github.com/jojin1709">JOJIN JOHN</a> · <a href="https://github.com/sponsors/jojin1709">❤️ Sponsor me</a> · <a href="https://www.linkedin.com/in/jojin-john/">LinkedIn</a></p>

<p align="center">
  <a href="https://jojin1709.github.io/uniemu/#walkthrough">
    <img src="docs/assets/promo-preview.webp" alt="UniEmu Walkthrough — Download, One-Click Emulator Setup, Library, Play &amp; Diagnostics" width="100%" />
  </a>
  <br />
  <sub>
    Auto-playing walkthrough preview · <a href="https://jojin1709.github.io/uniemu/#walkthrough">Watch full 1080p60 video with voiceover &amp; audio</a> · <a href="https://jojin1709.github.io/uniemu/assets/promo-walkthrough.mp4">Download MP4</a>
  </sub>
</p>

<sub>UniEmu is strictly a launcher/frontend — no copyrighted BIOS, firmware, decryption keys, or games are included.</sub>

---

## Why UniEmu

- **Zero Webview Overhead** — Native Rust binary with Slint UI, smooth PS5-style tile/backdrop transitions, and procedural `rodio` UI sound effects.
- **One-Click Emulators & UniEmu Store** — Download and update `shadPS4`, `KytyPS5`, and `Xenia Canary` with live `%` progress bars, plus links to open-source homebrew SDKs (`OpenOrbis`, `LibOrbisPkg`, `LibXenon`).
- **In-App `.pkg` & Archive Extractors** — Unpack PS4 `.pkg` files (`LibOrbisPkg` / `PkgTool` with full `sce_sys/` metadata) and password-protected `.rar` / `.7z` / `.zip` archives right inside UniEmu.
- **Smart Library & Folder Scanner** — Recursively detects `.iso`, `.pkg`, `.xex`, `.elf`, `.bin`+`.cue`, and unpacked `eboot.bin` / `default.xex` folders, extracts `param.sfo` / `param.json` titles and `icon0.png` cover art, and tracks playtime in SQLite (`%LOCALAPPDATA%\UniEmu`).
- **Controller-First UX** — Live `gilrs` gamepad polling, keyboard (`F11` fullscreen) + mouse navigation, built-in `shadPS4` keyboard reference, **Stop Game** process-tree cleanup, and **Open Save / Game Folder**.
- **System Diagnostics & Auto-Updater** — Check CPU, GPU, RAM, and Vulkan readiness at a glance and install new GitHub releases in-app with live download progress.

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
| **PS4** | `shadPS4` | Works for many games | Uses unpacked folders (`eboot.bin` + `sce_sys/`) or in-app `.pkg` extraction; PSVR & online PSN apps are not supported by `shadPS4`. |
| **PS5** | `KytyPS5` | Experimental | Early homebrew & demos (`eboot.bin` + `sce_sys/param.json`). |
| **Xbox 360** | `Xenia Canary` | Works for many games | Supports `.iso`, `.xex`, and unpacked `default.xex` folders. |
| **Xbox One** | Custom Runner | Waiting | Launch any custom emulator executable you configure. |
| **Xbox Series X\|S** | Custom Runner | Waiting | Launch any custom emulator executable you configure. |

---

## Download & Install

1. Download **`UniEmu-Setup.exe`** (Windows installer) or **`UniEmu-portable.zip`** (portable) from **[GitHub Releases](https://github.com/jojin1709/uniemu/releases/latest)**.
2. Run `UniEmu-Setup.exe` (if Windows SmartScreen prompts for new unsigned apps, click **More info → Run anyway**).
3. Open **UniEmu**, install an emulator in **Emulators** or **Store**, add your game folder, and press **Play**.

> **System Requirements:** Windows 10 or 11 (64-bit) with a Vulkan-capable GPU for external emulators.

---

## Controls

| Action | Keyboard | Gamepad (`gilrs`) | Mouse |
| --- | --- | --- | --- |
| Move / Scroll | Arrow Keys | D-Pad / Left Stick | Hover / Click |
| Select / Play | `Enter` / `Space` | `A` / Cross | Click tile or Play |
| Back / Close | `Esc` / `Backspace` | `B` / Circle | Click Back / Backdrop |
| Game Options | `Tab` | `Start` / Options | Click `...` button |
| Fullscreen | `F11` | — | Window maximize |

<sub>Click the **Controller (`PC Keyboard`)** card on the Home screen anytime to view in-game `shadPS4` keyboard bindings (`N` = Cross, `B` = Circle, `C` = Triangle, `V` = Square, `WASD` / `IJKL` sticks).</sub>

---

## Architecture

```mermaid
flowchart LR
    UI["launcher (Slint + gilrs)"] --> REG["emu-core (EmulatorCore + Registry)"]
    UI --> LIB["library (SQLite + Scanner)"]
    UI --> SET["settings (settings.json)"]
    SET --> REG
    REG --> EXT["ExternalCore (shadPS4, KytyPS5, Xenia)"]
    REG -. "Future" .-> NAT["Native Cores"]
```

| Crate | Responsibility |
| --- | --- |
| [`crates/emu-core`](crates/emu-core) | `EmulatorCore` trait, `Console`, `Game`, `Compatibility`, `Registry`, and `ExternalCore` (`{game}` arg substitution). |
| [`crates/library`](crates/library) | Embedded SQLite (`rusqlite`) library, background folder scanner, playtime & `last_played` tracking. |
| [`crates/settings`](crates/settings) | JSON `settings.json` persistence for emulator paths, game folders, controller options, UI sounds, and window state. |
| [`crates/launcher`](crates/launcher) | Slint desktop UI, cover art & `param.sfo` parsing, `gilrs` gamepad bridge, `.pkg`/archive extractors, auto-updater, and process cleanup. |

---

## Sponsors

<p align="center">
  <strong>UniEmu</strong> is free for personal use. If it improved your setup or saved you time, please consider sponsoring development.<br>
  Your support helps cover code-signing certificates, testing hardware, and new features.
</p>

<p align="center">
  <a href="https://github.com/sponsors/jojin1709"><img src="https://img.shields.io/badge/Sponsor_on_GitHub-%E2%9D%A4-db61a2?style=for-the-badge&logo=githubsponsors&logoColor=white" alt="Sponsor on GitHub"></a>
  <a href="https://buymeacoffee.com/jojin1709"><img src="https://img.shields.io/badge/Buy_me_a_coffee-%E2%98%95-FFDD00?style=for-the-badge&logo=buymeacoffee&logoColor=black" alt="Buy me a coffee"></a>
</p>

---

## License & Policies

UniEmu is **source-available** under the **[UniEmu Source-Available License v1.0](LICENSE)** (*You may use it. You may not copy or redistribute it.*).  
UniEmu uses **Slint** under the Slint Royalty-free Desktop, Mobile, and Web Applications License — Made with [Slint](https://slint.dev).

- [LICENSE](LICENSE) · [THIRD_PARTY_NOTICES.md](THIRD_PARTY_NOTICES.md) · [PRIVACY.md](PRIVACY.md) · [SECURITY.md](SECURITY.md) · [CONTRIBUTING.md](CONTRIBUTING.md) · [CODE_OF_CONDUCT.md](CODE_OF_CONDUCT.md) · [CHANGELOG.md](CHANGELOG.md)

<p align="center">
  <sub>Developed by <strong>JOJIN JOHN</strong> · <a href="mailto:jojinn1709@gmail.com">jojinn1709@gmail.com</a> · Independent project, not affiliated with Sony Interactive Entertainment or Microsoft Corporation.</sub>
</p>
