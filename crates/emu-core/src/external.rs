// Copyright (c) 2026 JOJIN JOHN. All rights reserved. See LICENSE.
use crate::{Console, CoreError, EmulatorCore, Game, LaunchConfig};
use std::path::{Path, PathBuf};
use std::process::{Child, Command};

/// Placeholder token replaced with the game's ROM/package path.
pub const GAME_PLACEHOLDER: &str = "{game}";

/// Substitutes `{game}` placeholders in `template_args` and `extra_args`.
///
/// If `{game}` does not appear anywhere in `template_args` or `extra_args`,
/// `game_path` is appended as the final argument so emulators with empty
/// argument templates still receive the target file.
pub fn substitute_args(
    template_args: &[String],
    extra_args: &[String],
    game_path: &Path,
) -> Vec<String> {
    let game_str = game_path.to_string_lossy();
    let mut substituted_any = false;
    let mut result = Vec::with_capacity(template_args.len() + extra_args.len() + 1);

    for arg in template_args.iter().chain(extra_args.iter()) {
        if arg.contains(GAME_PLACEHOLDER) {
            substituted_any = true;
            result.push(arg.replace(GAME_PLACEHOLDER, &game_str));
        } else {
            result.push(arg.clone());
        }
    }

    if !substituted_any {
        result.push(game_str.into_owned());
    }

    result
}

/// An [`EmulatorCore`] backed by an external emulator executable.
#[derive(Debug, Clone)]
pub struct ExternalCore {
    id: String,
    name: String,
    consoles: Vec<Console>,
    executable: Option<PathBuf>,
    default_args: Vec<String>,
}

impl ExternalCore {
    /// Creates a new external emulator definition.
    pub fn new(
        id: impl Into<String>,
        name: impl Into<String>,
        consoles: Vec<Console>,
        executable: Option<PathBuf>,
        default_args: Vec<String>,
    ) -> Self {
        Self {
            id: id.into(),
            name: name.into(),
            consoles,
            executable,
            default_args,
        }
    }

    /// Updates the executable path at runtime (e.g. after user browses in Settings).
    pub fn set_executable(&mut self, executable: Option<PathBuf>) {
        self.executable = executable;
    }

    /// Returns the default argument template.
    pub fn default_args(&self) -> &[String] {
        &self.default_args
    }
}

fn is_valid_executable_extension(path: &Path) -> bool {
    #[cfg(target_os = "windows")]
    {
        path.extension()
            .and_then(|e| e.to_str())
            .is_some_and(|e| e.eq_ignore_ascii_case("exe"))
    }
    #[cfg(not(target_os = "windows"))]
    {
        let _ = path;
        true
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
        self.executable.as_ref().is_some_and(|path| {
            path.is_file() && is_valid_executable_extension(path)
        })
    }

    fn executable_path(&self) -> Option<&Path> {
        self.executable.as_deref()
    }

    fn build_command(&self, game: &Game, config: &LaunchConfig) -> Result<Command, CoreError> {
        if !self.consoles.contains(&game.console) {
            return Err(CoreError::UnsupportedConsole(game.console));
        }

        let exe = self
            .executable
            .as_ref()
            .filter(|p| !p.as_os_str().is_empty())
            .ok_or(CoreError::ExecutableNotConfigured {
                console: game.console,
            })?;

        if !is_valid_executable_extension(exe) {
            return Err(CoreError::ExecutableNotConfigured {
                console: game.console,
            });
        }

        if !exe.is_file() {
            return Err(CoreError::EmulatorNotFound {
                console: game.console,
                path: exe.clone(),
            });
        }

        if !game.rom_path.exists() {
            return Err(CoreError::GameFileNotFound(game.rom_path.clone()));
        }

        let args = substitute_args(&self.default_args, &config.extra_args, &game.rom_path);
        let mut cmd = Command::new(exe);
        cmd.args(&args);

        if let Some(dir) = &config.working_dir {
            cmd.current_dir(dir);
        } else if let Some(parent) = exe.parent().filter(|p| !p.as_os_str().is_empty()) {
            cmd.current_dir(parent);
        }

        Ok(cmd)
    }

    fn launch(&self, game: &Game, config: &LaunchConfig) -> Result<Child, CoreError> {
        let mut cmd = self.build_command(game, config)?;
        let program = PathBuf::from(cmd.get_program());
        cmd.spawn()
            .map_err(|source| CoreError::SpawnFailed { program, source })
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use std::fs::File;
    use tempfile::tempdir;

    fn sample_game(rom_path: PathBuf, console: Console) -> Game {
        Game {
            id: "test-game".to_string(),
            title: "Test Game".to_string(),
            console,
            rom_path,
            cover_path: None,
            last_played: None,
            total_playtime_secs: 0,
            is_favorite: false,
            launch_args: None,
            latest_update: None,
            achievements_pct: None,
            compatibility: crate::Compatibility::Unknown,
        }
    }

    #[test]
    fn substitute_args_replaces_standalone_placeholder() {
        let template = vec!["--fullscreen".to_string(), "{game}".to_string()];
        let extra = vec!["--no-gui".to_string()];
        let rom = Path::new("/games/ps4/bloodborne.pkg");

        let args = substitute_args(&template, &extra, rom);
        assert_eq!(
            args,
            vec!["--fullscreen", "/games/ps4/bloodborne.pkg", "--no-gui"]
        );
    }

    #[test]
    fn substitute_args_replaces_inline_placeholder() {
        let template = vec!["--boot={game}".to_string(), "--quiet".to_string()];
        let rom = Path::new("C:\\Games\\halo.iso");

        let args = substitute_args(&template, &[], rom);
        assert_eq!(args, vec!["--boot=C:\\Games\\halo.iso", "--quiet"]);
    }

    #[test]
    fn substitute_args_appends_game_when_no_placeholder_present() {
        let template = vec!["--fullscreen".to_string()];
        let extra = vec!["--vsync".to_string()];
        let rom = Path::new("/games/halo.xex");

        let args = substitute_args(&template, &extra, rom);
        assert_eq!(args, vec!["--fullscreen", "--vsync", "/games/halo.xex"]);
    }

    #[test]
    fn build_command_substitutes_args_and_validates_paths() {
        let dir = tempdir().expect("tempdir");
        let exe_path = dir.path().join("shadps4.exe");
        let rom_path = dir.path().join("eclipse.pkg");
        File::create(&exe_path).expect("create fake exe");
        File::create(&rom_path).expect("create fake rom");

        let core = ExternalCore::new(
            "shadps4",
            "shadPS4",
            vec![Console::Ps4],
            Some(exe_path.clone()),
            vec!["-g".to_string(), "{game}".to_string()],
        );
        let game = sample_game(rom_path.clone(), Console::Ps4);
        let config = LaunchConfig::from_args_str(Some("--fullscreen"));

        let cmd = core
            .build_command(&game, &config)
            .expect("build_command should succeed");
        assert_eq!(cmd.get_program(), exe_path.as_os_str());
        let cmd_args: Vec<String> = cmd
            .get_args()
            .map(|a| a.to_string_lossy().into_owned())
            .collect();
        assert_eq!(
            cmd_args,
            vec!["-g", &rom_path.to_string_lossy(), "--fullscreen"]
        );
    }

    #[test]
    fn build_command_errors_when_executable_missing() {
        let dir = tempdir().expect("tempdir");
        let rom_path = dir.path().join("game.iso");
        File::create(&rom_path).expect("create fake rom");

        let core = ExternalCore::new(
            "xenia",
            "Xenia",
            vec![Console::Xbox360],
            Some(dir.path().join("missing.exe")),
            vec![],
        );
        let game = sample_game(rom_path, Console::Xbox360);
        let err = core
            .build_command(&game, &LaunchConfig::default())
            .expect_err("should fail when exe is missing");
        assert!(matches!(err, CoreError::EmulatorNotFound { .. }));
    }
}
