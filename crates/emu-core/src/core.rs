// Copyright (c) 2026 JOJIN JOHN. All rights reserved. See LICENSE.
use std::path::{Path, PathBuf};
use std::process::{Child, Command};

use crate::{Console, EmuError, Game};

/// Options passed when launching a game.
#[derive(Debug, Clone, Default)]
pub struct LaunchOptions {
    /// Additional arguments appended after the core's default arguments.
    pub extra_args: Vec<String>,
    /// Whether fullscreen mode was requested.
    pub fullscreen: bool,
}

impl LaunchOptions {
    /// Splits a raw space-separated argument string (respecting double quotes) into tokens.
    pub fn parse_args(raw: &str) -> Vec<String> {
        let mut args = Vec::new();
        let mut current = String::new();
        let mut in_quotes = false;

        for ch in raw.chars() {
            match ch {
                '"' => in_quotes = !in_quotes,
                c if c.is_whitespace() && !in_quotes => {
                    if !current.is_empty() {
                        args.push(std::mem::take(&mut current));
                    }
                }
                c => current.push(c),
            }
        }
        if !current.is_empty() {
            args.push(current);
        }
        args
    }
}

/// Trait implemented by all emulator backends (external processes or future native cores).
pub trait EmulatorCore: Send + Sync {
    /// Stable identifier for this emulator core (e.g. "shadps4", "xenia").
    fn id(&self) -> &str;

    /// Human-readable display name (e.g. "shadPS4", "Xenia Canary").
    fn name(&self) -> &str;

    /// Consoles supported by this core.
    fn supported_consoles(&self) -> &[Console];

    /// Returns `true` if the emulator executable/core is installed and ready.
    fn is_available(&self) -> bool;

    /// Returns the configured executable path if this is an external emulator.
    fn executable_path(&self) -> Option<&Path> {
        None
    }

    /// Launches `game` and returns the spawned child process handle.
    fn launch(&self, game: &Game, opts: &LaunchOptions) -> Result<Child, EmuError>;
}

/// An emulator core that runs as an external OS process.
#[derive(Debug, Clone)]
pub struct ExternalCore {
    id: String,
    name: String,
    consoles: Vec<Console>,
    exe_path: PathBuf,
    default_args: Vec<String>,
}

impl ExternalCore {
    /// Creates a new `ExternalCore` definition.
    pub fn new(
        id: impl Into<String>,
        name: impl Into<String>,
        consoles: Vec<Console>,
        exe_path: PathBuf,
        default_args: Vec<String>,
    ) -> Self {
        Self {
            id: id.into(),
            name: name.into(),
            consoles,
            exe_path,
            default_args,
        }
    }

    /// Builds the final argument list by substituting `{game}` with `game_path`.
    ///
    /// If `{game}` does not appear anywhere in `default_args`, `game_path` is
    /// appended after `default_args`. `extra_args` are appended at the end.
    pub fn build_args(&self, game_path: &Path, extra_args: &[String]) -> Vec<String> {
        let game_str = game_path.to_string_lossy();
        let mut substituted = false;
        let mut result = Vec::with_capacity(self.default_args.len() + extra_args.len() + 1);

        for arg in &self.default_args {
            if arg.contains("{game}") {
                result.push(arg.replace("{game}", &game_str));
                substituted = true;
            } else {
                result.push(arg.clone());
            }
        }

        if !substituted {
            result.push(game_str.into_owned());
        }

        result.extend(extra_args.iter().cloned());
        result
    }
}

impl EmulatorCore for ExternalCore {
    fn id(&self) -> &str {
        &self.id
    }

    fn name(&self) -> &str {
        &self.name
    }

    fn supported_consoles(&self) -> &[Console] {
        &self.consoles
    }

    fn is_available(&self) -> bool {
        !self.exe_path.as_os_str().is_empty() && self.exe_path.is_file()
    }

    fn executable_path(&self) -> Option<&Path> {
        if self.exe_path.as_os_str().is_empty() {
            None
        } else {
            Some(&self.exe_path)
        }
    }

    fn launch(&self, game: &Game, opts: &LaunchOptions) -> Result<Child, EmuError> {
        if !self.consoles.contains(&game.console) {
            return Err(EmuError::UnsupportedConsole(game.console));
        }
        if !self.is_available() {
            return Err(EmuError::EmulatorNotFound(self.exe_path.clone()));
        }
        if !game.rom_path.exists() {
            return Err(EmuError::GameNotFound(game.rom_path.clone()));
        }

        let mut extra = Vec::new();
        if let Some(raw) = &game.launch_args {
            extra.extend(LaunchOptions::parse_args(raw));
        }
        extra.extend(opts.extra_args.iter().cloned());

        let args = self.build_args(&game.rom_path, &extra);
        let child = Command::new(&self.exe_path).args(&args).spawn()?;
        Ok(child)
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    fn sample_core(default_args: Vec<&str>) -> ExternalCore {
        ExternalCore::new(
            "xenia",
            "Xenia",
            vec![Console::Xbox360],
            PathBuf::from("C:/Emulators/xenia.exe"),
            default_args.into_iter().map(String::from).collect(),
        )
    }

    #[test]
    fn substitutes_standalone_game_placeholder() {
        let core = sample_core(vec!["--fullscreen", "{game}"]);
        let args = core.build_args(Path::new("D:/Games/Halo3.iso"), &[]);
        assert_eq!(args, vec!["--fullscreen", "D:/Games/Halo3.iso"]);
    }

    #[test]
    fn substitutes_embedded_game_placeholder() {
        let core = sample_core(vec!["--game={game}", "--vsync"]);
        let args = core.build_args(Path::new("/roms/game.pkg"), &[]);
        assert_eq!(args, vec!["--game=/roms/game.pkg", "--vsync"]);
    }

    #[test]
    fn appends_game_path_when_no_placeholder_present() {
        let core = sample_core(vec!["--fullscreen"]);
        let args = core.build_args(Path::new("D:/Games/Game.xex"), &[]);
        assert_eq!(args, vec!["--fullscreen", "D:/Games/Game.xex"]);
    }

    #[test]
    fn appends_extra_args_after_game_path() {
        let core = sample_core(vec!["{game}"]);
        let extra = vec!["--fps=60".to_string(), "--windowed".to_string()];
        let args = core.build_args(Path::new("game.iso"), &extra);
        assert_eq!(args, vec!["game.iso", "--fps=60", "--windowed"]);
    }

    #[test]
    fn substitutes_multiple_placeholders() {
        let core = sample_core(vec!["--primary", "{game}", "--backup={game}"]);
        let args = core.build_args(Path::new("rom.bin"), &[]);
        assert_eq!(
            args,
            vec!["--primary", "rom.bin", "--backup=rom.bin"]
        );
    }

    #[test]
    fn parses_quoted_launch_args() {
        let parsed = LaunchOptions::parse_args(r#"--name "My Game" --fullscreen"#);
        assert_eq!(parsed, vec!["--name", "My Game", "--fullscreen"]);
    }
}
