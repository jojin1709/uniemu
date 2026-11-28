// Copyright (c) 2026 JOJIN JOHN. All rights reserved. See LICENSE.
use crate::Console;
use serde::{Deserialize, Serialize};
use std::path::PathBuf;

/// User-editable emulation compatibility rating for a game.
#[derive(Debug, Clone, Copy, PartialEq, Eq, Default, Serialize, Deserialize)]
pub enum Compatibility {
    #[default]
    Unknown,
    Boots,
    InGame,
    Playable,
}

impl Compatibility {
    pub const fn display_name(self) -> &'static str {
        match self {
            Self::Unknown => "Unknown",
            Self::Boots => "Boots",
            Self::InGame => "In-game",
            Self::Playable => "Playable",
        }
    }

    pub const fn short_id(self) -> &'static str {
        match self {
            Self::Unknown => "unknown",
            Self::Boots => "boots",
            Self::InGame => "ingame",
            Self::Playable => "playable",
        }
    }

    pub fn from_id(s: &str) -> Self {
        match s.trim().to_ascii_lowercase().as_str() {
            "boots" => Self::Boots,
            "ingame" | "in-game" => Self::InGame,
            "playable" => Self::Playable,
            _ => Self::Unknown,
        }
    }

    pub const fn next(self) -> Self {
        match self {
            Self::Unknown => Self::Boots,
            Self::Boots => Self::InGame,
            Self::InGame => Self::Playable,
            Self::Playable => Self::Unknown,
        }
    }
}

/// Metadata for a single game entry in the launcher.
#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize)]
pub struct Game {
    pub id: String,
    pub title: String,
    pub console: Console,
    pub rom_path: PathBuf,
    pub cover_path: Option<PathBuf>,
    /// Unix timestamp (seconds) of the last time this game was launched.
    pub last_played: Option<i64>,
    /// Total accumulated playtime in seconds.
    pub total_playtime_secs: u64,
    pub is_favorite: bool,
    /// Optional per-game extra CLI arguments.
    pub launch_args: Option<String>,
    pub latest_update: Option<String>,
    pub achievements_pct: Option<u8>,
    #[serde(default)]
    pub compatibility: Compatibility,
}

/// Runtime options passed when launching a game.
#[derive(Debug, Clone, Default)]
pub struct LaunchConfig {
    /// Additional arguments (for example, per-game overrides).
    pub extra_args: Vec<String>,
    /// Optional working directory override.
    pub working_dir: Option<PathBuf>,
}

impl LaunchConfig {
    /// Parses a whitespace-separated argument string into [`LaunchConfig::extra_args`].
    pub fn from_args_str(args: Option<&str>) -> Self {
        let extra_args = args
            .map(split_shell_like_args)
            .unwrap_or_default();
        Self {
            extra_args,
            working_dir: None,
        }
    }
}

/// Splits an argument string on whitespace while respecting simple double quotes.
pub fn split_shell_like_args(input: &str) -> Vec<String> {
    let mut out = Vec::new();
    let mut current = String::new();
    let mut in_quotes = false;

    for ch in input.chars() {
        match ch {
            '"' => {
                in_quotes = !in_quotes;
            }
            c if c.is_whitespace() && !in_quotes => {
                if !current.is_empty() {
                    out.push(std::mem::take(&mut current));
                }
            }
            c => current.push(c),
        }
    }
    if !current.is_empty() {
        out.push(current);
    }
    out
}
