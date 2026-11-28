# Privacy Policy

UniEmu is a **local-only** desktop application.

## What UniEmu Does Not Collect
- **No telemetry or analytics**: UniEmu does not track usage, crashes, or hardware identifiers.
- **No accounts or sign-in**: UniEmu does not require or store user accounts.
- **No network calls from the launcher**: Verified against the application source code (`crates/launcher/src/main.rs`), the UniEmu desktop binary makes **zero** outbound network requests.

## Where Your Data Is Stored
All application data is stored locally on your machine:
- `settings.json` (emulator executable paths, game folders, controller preferences)
- `library.db` (SQLite database of scanned games, favorites, launch args, and playtime)

Location:
- **Windows**: `%APPDATA%\UniEmu` (falling back to `%LOCALAPPDATA%\UniEmu` if `APPDATA` is unset)
- **Linux**: `$XDG_DATA_HOME/uniemu` (or `~/.local/share/uniemu`)

## Project Website (`docs/`)
The optional static project website hosted on GitHub Pages (`https://jojin1709.github.io/uniemu/`) makes a single read-only client-side request to the public GitHub Releases API (`https://api.github.com/repos/jojin1709/uniemu/releases/latest`) to display the latest download links, and loads the `Inter` font from Google Fonts.
