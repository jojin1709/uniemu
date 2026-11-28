// Copyright (c) 2026 JOJIN JOHN. All rights reserved. See LICENSE.
use crate::Console;
use std::path::PathBuf;
use thiserror::Error;

/// Errors returned by [`crate::EmulatorCore`] and [`crate::Registry`].
#[derive(Debug, Error)]
pub enum CoreError {
    #[error("No emulator executable configured for {console}")]
    ExecutableNotConfigured { console: Console },

    #[error("Emulator executable for {console} not found at {path}")]
    EmulatorNotFound { console: Console, path: PathBuf },

    #[error("Game file not found at {0}")]
    GameFileNotFound(PathBuf),

    #[error("Console {0} is not supported by this core")]
    UnsupportedConsole(Console),

    #[error("No emulator core registered for {0}")]
    NoCoreForConsole(Console),

    #[error("Failed to launch emulator {program}: {source}")]
    SpawnFailed {
        program: PathBuf,
        #[source]
        source: std::io::Error,
    },
}
