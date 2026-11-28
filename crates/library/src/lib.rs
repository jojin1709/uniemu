// Copyright (c) 2026 JOJIN JOHN. All rights reserved. See LICENSE.
//! SQLite-backed game library, folder scanner, and playtime tracking for UniEmu.

pub mod db;
pub mod error;
pub mod scanner;

pub use db::LibraryDb;
pub use error::LibraryError;
pub use scanner::{
    guess_console, is_supported_rom, scan_folders, title_from_filename, ScannedGame,
    SUPPORTED_EXTENSIONS,
};
