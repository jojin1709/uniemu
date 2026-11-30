// Copyright (c) 2026 JOJIN JOHN. All rights reserved. See LICENSE.
//! JSON-persisted application settings for emulators, game folders, and controller options.

use emu_core::{Console, ExternalCore, LaunchConfig, Registry};
use serde::{Deserialize, Serialize};
use std::path::{Path, PathBuf};
use std::sync::Arc;
use thiserror::Error;

/// Errors returned while loading or saving settings.
#[derive(Debug, Error)]
pub enum SettingsError {
    #[error("I/O error accessing settings file: {0}")]
    Io(#[from] std::io::Error),

    #[error("Failed to parse or serialize settings JSON: {0}")]
    Json(#[from] serde_json::Error),
}

/// Configuration for a single external emulator executable.
#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize)]
pub struct EmulatorConfig {
    pub id: String,
    pub name: String,
    pub consoles: Vec<Console>,
    pub executable: Option<PathBuf>,
    pub default_args: Vec<String>,
}

/// Gamepad / controller preferences.
#[derive(Debug, Clone, PartialEq, Serialize, Deserialize)]
pub struct ControllerSettings {
    pub enabled: bool,
    pub deadzone: f32,
    pub swap_confirm_cancel: bool,
}

impl Default for ControllerSettings {
    fn default() -> Self {
        Self {
            enabled: true,
            deadzone: 0.28,
            swap_confirm_cancel: false,
        }
    }
}

/// Persisted window geometry.
#[derive(Debug, Clone, PartialEq, Eq, Default, Serialize, Deserialize)]
pub struct WindowState {
    pub width: Option<u32>,
    pub height: Option<u32>,
    pub x: Option<i32>,
    pub y: Option<i32>,
    pub maximized: bool,
}

fn default_true() -> bool {
    true
}

/// Root settings persisted to `settings.json`.
#[derive(Debug, Clone, PartialEq, Serialize, Deserialize)]
pub struct AppSettings {
    pub emulators: Vec<EmulatorConfig>,
    pub game_folders: Vec<PathBuf>,
    #[serde(default)]
    pub controller: ControllerSettings,
    #[serde(default)]
    pub fullscreen_on_launch: bool,
    #[serde(default = "default_true")]
    pub ui_sounds: bool,
    #[serde(default)]
    pub window: WindowState,
}

impl Default for AppSettings {
    fn default() -> Self {
        Self {
            emulators: default_emulators(),
            game_folders: Vec::new(),
            controller: ControllerSettings::default(),
            fullscreen_on_launch: false,
            ui_sounds: true,
            window: WindowState::default(),
        }
    }
}

/// Built-in emulator presets for shadPS4, KytyPS5, Xenia Canary, and custom runners.
pub fn default_emulators() -> Vec<EmulatorConfig> {
    vec![
        EmulatorConfig {
            id: "shadps4".to_string(),
            name: "shadPS4".to_string(),
            consoles: vec![Console::Ps4],
            executable: None,
            default_args: vec!["{game}".to_string()],
        },
        EmulatorConfig {
            id: "kyty".to_string(),
            name: "KytyPS5".to_string(),
            consoles: vec![Console::Ps5],
            executable: None,
            default_args: vec!["{game}".to_string()],
        },
        EmulatorConfig {
            id: "xenia".to_string(),
            name: "Xenia Canary".to_string(),
            consoles: vec![Console::Xbox360],
            executable: None,
            default_args: vec!["--fullscreen".to_string(), "{game}".to_string()],
        },
        EmulatorConfig {
            id: "xboxone-ext".to_string(),
            name: "Xbox One Runner".to_string(),
            consoles: vec![Console::XboxOne],
            executable: None,
            default_args: vec!["{game}".to_string()],
        },
        EmulatorConfig {
            id: "xboxseries-ext".to_string(),
            name: "Xbox Series Runner".to_string(),
            consoles: vec![Console::XboxSeries],
            executable: None,
            default_args: vec!["{game}".to_string()],
        },
    ]
}

impl AppSettings {
    /// Loads settings from `path`, returning defaults if the file does not exist yet.
    /// Automatically appends any newly added built-in emulator presets and keeps PS4/PS5 slots separated.
    pub fn load_or_default(path: &Path) -> Result<Self, SettingsError> {
        if !path.exists() {
            return Ok(Self::default());
        }
        let raw = std::fs::read_to_string(path)?;
        let mut parsed: Self = serde_json::from_str(&raw)?;
        for preset in default_emulators() {
            if let Some(existing) = parsed.emulators.iter_mut().find(|e| e.id == preset.id) {
                if preset.id == "shadps4" || preset.id == "kyty" {
                    existing.consoles = preset.consoles;
                }
            } else {
                parsed.emulators.push(preset);
            }
        }
        #[cfg(target_os = "windows")]
        for emu in &mut parsed.emulators {
            if let Some(exe) = &emu.executable {
                let is_exe = exe
                    .extension()
                    .and_then(|e| e.to_str())
                    .is_some_and(|e| e.eq_ignore_ascii_case("exe"));
                if !is_exe {
                    emu.executable = None;
                }
            }
        }
        // Keep built-in emulators in canonical order (shadPS4, KytyPS5, Xenia, Xbox One, Xbox Series)
        let order = ["shadps4", "kyty", "xenia", "xboxone-ext", "xboxseries-ext"];
        parsed.emulators.sort_by_key(|e| {
            order
                .iter()
                .position(|&id| id == e.id)
                .unwrap_or(order.len())
        });
        Ok(parsed)
    }

    /// Saves settings to `path`, creating parent directories if needed.
    pub fn save(&self, path: &Path) -> Result<(), SettingsError> {
        if let Some(parent) = path.parent() {
            if !parent.as_os_str().is_empty() {
                std::fs::create_dir_all(parent)?;
            }
        }
        let json = serde_json::to_string_pretty(self)?;
        std::fs::write(path, json)?;
        Ok(())
    }

    /// Updates the executable path for an emulator by ID.
    pub fn set_emulator_path(&mut self, emulator_id: &str, exe: Option<PathBuf>) -> bool {
        if let Some(emu) = self.emulators.iter_mut().find(|e| e.id == emulator_id) {
            emu.executable = exe;
            return true;
        }
        false
    }

    /// Updates the default CLI arguments for an emulator by ID.
    pub fn set_emulator_args(&mut self, emulator_id: &str, raw_args: &str) -> bool {
        if let Some(emu) = self.emulators.iter_mut().find(|e| e.id == emulator_id) {
            let parsed = LaunchConfig::from_args_str(Some(raw_args)).extra_args;
            emu.default_args = if parsed.is_empty() {
                vec!["{game}".to_string()]
            } else {
                parsed
            };
            return true;
        }
        false
    }

    /// Resets an emulator's `default_args` back to its built-in preset.
    pub fn apply_emulator_preset(&mut self, emulator_id: &str) -> bool {
        let Some(preset) = default_emulators().into_iter().find(|p| p.id == emulator_id) else {
            return false;
        };
        if let Some(emu) = self.emulators.iter_mut().find(|e| e.id == emulator_id) {
            emu.default_args = preset.default_args;
            return true;
        }
        false
    }

    /// Builds an [`emu_core::Registry`] from the configured external emulators.
    pub fn build_registry(&self) -> Registry {
        let mut registry = Registry::new();
        for emu in &self.emulators {
            let core = ExternalCore::new(
                emu.id.clone(),
                emu.name.clone(),
                emu.consoles.clone(),
                emu.executable.clone(),
                emu.default_args.clone(),
            );
            registry.register(Arc::new(core));
        }
        registry
    }
}

/// Returns the platform-appropriate UniEmu data directory.
pub fn default_data_dir() -> PathBuf {
    #[cfg(target_os = "windows")]
    {
        if let Ok(local) = std::env::var("LOCALAPPDATA") {
            return PathBuf::from(local).join("UniEmu");
        }
        if let Ok(appdata) = std::env::var("APPDATA") {
            return PathBuf::from(appdata).join("UniEmu");
        }
    }
    if let Ok(xdg) = std::env::var("XDG_DATA_HOME") {
        return PathBuf::from(xdg).join("uniemu");
    }
    if let Ok(home) = std::env::var("HOME") {
        return PathBuf::from(home).join(".local").join("share").join("uniemu");
    }
    PathBuf::from(".uniemu")
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn settings_roundtrip_and_registry() {
        let temp = std::env::temp_dir().join("uniemu_settings_test.json");
        let _ = std::fs::remove_file(&temp);

        let mut settings = AppSettings::default();
        assert!(settings.set_emulator_path("shadps4", Some(PathBuf::from("C:/emus/shadps4.exe"))));
        settings.game_folders.push(PathBuf::from("D:/Games"));
        settings.save(&temp).expect("save settings");

        let loaded = AppSettings::load_or_default(&temp).expect("load settings");
        assert_eq!(loaded, settings);

        let registry = loaded.build_registry();
        let ps4_core = registry.get_for_console(Console::Ps4).expect("ps4 core");
        assert_eq!(ps4_core.id(), "shadps4");

        let _ = std::fs::remove_file(&temp);
    }
}
