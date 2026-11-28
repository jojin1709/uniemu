// Copyright (c) 2026 JOJIN JOHN. All rights reserved. See LICENSE.
use crate::Console;
use serde::{Deserialize, Serialize};
use std::path::PathBuf;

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
