// Copyright (c) 2026 JOJIN JOHN. All rights reserved. See LICENSE.
use crate::{LibraryError, ScannedGame};
use chrono::Utc;
use emu_core::{Compatibility, Console, Game};
use rusqlite::{params, Connection};
use std::path::{Path, PathBuf};

/// SQLite-backed persistence for the user's game library.
pub struct LibraryDb {
    conn: Connection,
}

impl LibraryDb {
    /// Opens (or creates) the SQLite database at `path` and runs migrations.
    pub fn open(path: &Path) -> Result<Self, LibraryError> {
        if let Some(parent) = path.parent().filter(|p| !p.as_os_str().is_empty()) {
            std::fs::create_dir_all(parent)?;
        }
        let conn = Connection::open(path)?;
        let db = Self { conn };
        db.init_schema()?;
        Ok(db)
    }

    /// Opens an in-memory SQLite database (useful for tests).
    pub fn open_in_memory() -> Result<Self, LibraryError> {
        let conn = Connection::open_in_memory()?;
        let db = Self { conn };
        db.init_schema()?;
        Ok(db)
    }

    fn init_schema(&self) -> Result<(), LibraryError> {
        self.conn.execute_batch(
            "
            CREATE TABLE IF NOT EXISTS games (
                id TEXT PRIMARY KEY,
                title TEXT NOT NULL,
                console TEXT NOT NULL,
                rom_path TEXT NOT NULL UNIQUE,
                cover_path TEXT,
                last_played INTEGER,
                total_playtime_secs INTEGER NOT NULL DEFAULT 0,
                is_favorite INTEGER NOT NULL DEFAULT 0,
                launch_args TEXT,
                latest_update TEXT,
                achievements_pct INTEGER,
                compatibility TEXT NOT NULL DEFAULT 'unknown'
            );
            CREATE TABLE IF NOT EXISTS ignored_paths (
                rom_path TEXT PRIMARY KEY
            );
            ",
        )?;
        // Safe migration for existing databases created before `compatibility` existed
        let _ = self.conn.execute(
            "ALTER TABLE games ADD COLUMN compatibility TEXT NOT NULL DEFAULT 'unknown'",
            [],
        );
        Ok(())
    }

    /// Inserts newly scanned games without overwriting user customizations
    /// or re-adding paths previously removed by the user.
    pub fn upsert_scanned_games(&self, scanned: &[ScannedGame]) -> Result<usize, LibraryError> {
        let mut inserted = 0usize;
        let mut stmt = self.conn.prepare(
            "
            INSERT INTO games (id, title, console, rom_path, cover_path)
            SELECT ?1, ?2, ?3, ?4, ?5
            WHERE NOT EXISTS (
                SELECT 1 FROM ignored_paths WHERE LOWER(rom_path) = LOWER(?4)
            )
            ON CONFLICT(rom_path) DO UPDATE SET
                title = excluded.title,
                console = excluded.console,
                cover_path = COALESCE(games.cover_path, excluded.cover_path)
            ",
        )?;

        for game in scanned {
            let cover_str = game
                .cover_path
                .as_ref()
                .map(|p| p.to_string_lossy().into_owned());
            let rows = stmt.execute(params![
                game.id,
                game.title,
                game.console.short_id(),
                game.rom_path.to_string_lossy().as_ref(),
                cover_str,
            ])?;
            inserted += rows;
        }
        Ok(inserted)
    }

    /// Inserts or updates a full [`Game`] record.
    pub fn save_game(&self, game: &Game) -> Result<(), LibraryError> {
        self.conn.execute(
            "
            INSERT INTO games (
                id, title, console, rom_path, cover_path,
                last_played, total_playtime_secs, is_favorite,
                launch_args, latest_update, achievements_pct, compatibility
            )
            VALUES (?1, ?2, ?3, ?4, ?5, ?6, ?7, ?8, ?9, ?10, ?11, ?12)
            ON CONFLICT(id) DO UPDATE SET
                title = excluded.title,
                console = excluded.console,
                rom_path = excluded.rom_path,
                cover_path = excluded.cover_path,
                last_played = excluded.last_played,
                total_playtime_secs = excluded.total_playtime_secs,
                is_favorite = excluded.is_favorite,
                launch_args = excluded.launch_args,
                latest_update = excluded.latest_update,
                achievements_pct = excluded.achievements_pct,
                compatibility = excluded.compatibility
            ",
            params![
                game.id,
                game.title,
                game.console.short_id(),
                game.rom_path.to_string_lossy().as_ref(),
                game.cover_path.as_ref().map(|p| p.to_string_lossy().into_owned()),
                game.last_played,
                i64::try_from(game.total_playtime_secs).unwrap_or(i64::MAX),
                i32::from(game.is_favorite),
                game.launch_args,
                game.latest_update,
                game.achievements_pct.map(i32::from),
                game.compatibility.short_id(),
            ],
        )?;
        Ok(())
    }

    /// Returns all games ordered by most recently played, then favorites, then title.
    pub fn list_games(&self) -> Result<Vec<Game>, LibraryError> {
        let mut stmt = self.conn.prepare(
            "
            SELECT id, title, console, rom_path, cover_path,
                   last_played, total_playtime_secs, is_favorite,
                   launch_args, latest_update, achievements_pct, compatibility
            FROM games
            ORDER BY COALESCE(last_played, 0) DESC, is_favorite DESC, title COLLATE NOCASE ASC
            ",
        )?;

        let rows = stmt.query_map([], |row| {
            let console_str: String = row.get(2)?;
            let rom_str: String = row.get(3)?;
            let cover_str: Option<String> = row.get(4)?;
            let playtime: i64 = row.get(6)?;
            let fav: i32 = row.get(7)?;
            let ach: Option<i32> = row.get(10)?;
            let compat_str: String = row.get(11)?;

            Ok((
                row.get::<_, String>(0)?,
                row.get::<_, String>(1)?,
                console_str,
                rom_str,
                cover_str,
                row.get::<_, Option<i64>>(5)?,
                playtime,
                fav != 0,
                row.get::<_, Option<String>>(8)?,
                row.get::<_, Option<String>>(9)?,
                ach,
                compat_str,
            ))
        })?;

        let mut games = Vec::new();
        for item in rows {
            let (
                id,
                title,
                console_str,
                rom_str,
                cover_str,
                last_played,
                playtime,
                is_favorite,
                launch_args,
                latest_update,
                ach,
                compat_str,
            ) = item?;

            let console = Console::from_id(&console_str)
                .ok_or(LibraryError::UnknownConsole(console_str))?;

            games.push(Game {
                id,
                title,
                console,
                rom_path: PathBuf::from(rom_str),
                cover_path: cover_str.map(PathBuf::from),
                last_played,
                total_playtime_secs: u64::try_from(playtime.max(0)).unwrap_or(0),
                is_favorite,
                launch_args,
                latest_update,
                achievements_pct: ach.and_then(|v| u8::try_from(v.clamp(0, 100)).ok()),
                compatibility: Compatibility::from_id(&compat_str),
            });
        }

        Ok(games)
    }

    /// Updates `last_played` to the current UTC timestamp.
    pub fn record_launch(&self, game_id: &str) -> Result<(), LibraryError> {
        let now = Utc::now().timestamp();
        let updated = self.conn.execute(
            "UPDATE games SET last_played = ?1 WHERE id = ?2",
            params![now, game_id],
        )?;
        if updated == 0 {
            return Err(LibraryError::GameNotFound(game_id.to_string()));
        }
        Ok(())
    }

    /// Adds `elapsed_secs` to `total_playtime_secs`.
    pub fn add_playtime(&self, game_id: &str, elapsed_secs: u64) -> Result<(), LibraryError> {
        let delta = i64::try_from(elapsed_secs).unwrap_or(i64::MAX);
        let updated = self.conn.execute(
            "UPDATE games SET total_playtime_secs = total_playtime_secs + ?1 WHERE id = ?2",
            params![delta, game_id],
        )?;
        if updated == 0 {
            return Err(LibraryError::GameNotFound(game_id.to_string()));
        }
        Ok(())
    }

    /// Toggles or sets favorite state for a game.
    pub fn set_favorite(&self, game_id: &str, favorite: bool) -> Result<(), LibraryError> {
        let updated = self.conn.execute(
            "UPDATE games SET is_favorite = ?1 WHERE id = ?2",
            params![i32::from(favorite), game_id],
        )?;
        if updated == 0 {
            return Err(LibraryError::GameNotFound(game_id.to_string()));
        }
        Ok(())
    }

    /// Updates per-game launch arguments.
    pub fn set_launch_args(&self, game_id: &str, args: Option<&str>) -> Result<(), LibraryError> {
        let normalized = args.map(str::trim).filter(|s| !s.is_empty());
        let updated = self.conn.execute(
            "UPDATE games SET launch_args = ?1 WHERE id = ?2",
            params![normalized, game_id],
        )?;
        if updated == 0 {
            return Err(LibraryError::GameNotFound(game_id.to_string()));
        }
        Ok(())
    }

    /// Updates a game's custom cover image path.
    pub fn set_cover_path(&self, game_id: &str, cover: Option<&Path>) -> Result<(), LibraryError> {
        let cover_str = cover.map(|p| p.to_string_lossy().into_owned());
        let updated = self.conn.execute(
            "UPDATE games SET cover_path = ?1 WHERE id = ?2",
            params![cover_str, game_id],
        )?;
        if updated == 0 {
            return Err(LibraryError::GameNotFound(game_id.to_string()));
        }
        Ok(())
    }

    /// Updates a game's user-set compatibility status.
    pub fn set_compatibility(&self, game_id: &str, compat: Compatibility) -> Result<(), LibraryError> {
        let updated = self.conn.execute(
            "UPDATE games SET compatibility = ?1 WHERE id = ?2",
            params![compat.short_id(), game_id],
        )?;
        if updated == 0 {
            return Err(LibraryError::GameNotFound(game_id.to_string()));
        }
        Ok(())
    }

    /// Removes a game from the library database and records its ROM path in
    /// `ignored_paths` so future rescans do not re-add it.
    pub fn remove_game(&self, game_id: &str) -> Result<(), LibraryError> {
        let rom_path: Option<String> = self
            .conn
            .query_row(
                "SELECT rom_path FROM games WHERE id = ?1",
                params![game_id],
                |row| row.get(0),
            )
            .ok();

        let deleted = self
            .conn
            .execute("DELETE FROM games WHERE id = ?1", params![game_id])?;
        if deleted == 0 {
            return Err(LibraryError::GameNotFound(game_id.to_string()));
        }

        if let Some(path) = rom_path.filter(|p| !p.trim().is_empty()) {
            self.conn.execute(
                "INSERT OR IGNORE INTO ignored_paths (rom_path) VALUES (?1)",
                params![path],
            )?;
        }
        Ok(())
    }

    /// Removes all games from the library database (does not delete files on disk).
    pub fn clear_all_games(&self) -> Result<(), LibraryError> {
        self.conn.execute("DELETE FROM games", [])?;
        Ok(())
    }

    /// Prunes stale entries that violate current scanner rules (e.g. `target/.../dep-graph.bin`).
    pub fn prune_invalid_entries(&self) -> Result<usize, LibraryError> {
        let mut stmt = self.conn.prepare("SELECT id, rom_path FROM games")?;
        let rows: Vec<(String, String)> = stmt
            .query_map([], |row| Ok((row.get(0)?, row.get(1)?)))?
            .filter_map(Result::ok)
            .collect();

        let mut removed = 0usize;
        for (id, rom_path) in rows {
            let p = Path::new(&rom_path);
            if (!rom_path.is_empty() && !p.exists()) || !crate::scanner::is_valid_library_path(p) {
                removed += self.conn.execute("DELETE FROM games WHERE id = ?1", params![id])?;
            }
        }
        Ok(removed)
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn db_roundtrip_playtime_and_options() {
        let db = LibraryDb::open_in_memory().expect("open in memory");
        let scanned = vec![ScannedGame {
            id: "g1".into(),
            title: "Eclipse Realms".into(),
            console: Console::Ps5,
            rom_path: PathBuf::from("C:/Games/PS5/Eclipse.pkg"),
            cover_path: None,
        }];

        db.upsert_scanned_games(&scanned).expect("upsert");
        db.record_launch("g1").expect("record launch");
        db.add_playtime("g1", 3660).expect("add playtime");
        db.set_favorite("g1", true).expect("favorite");
        db.set_launch_args("g1", Some("--fullscreen")).expect("args");

        let games = db.list_games().expect("list");
        assert_eq!(games.len(), 1);
        let g = &games[0];
        assert!(g.last_played.is_some());
        assert_eq!(g.total_playtime_secs, 3660);
        assert!(g.is_favorite);
        assert_eq!(g.launch_args.as_deref(), Some("--fullscreen"));

        db.remove_game("g1").expect("remove");
        assert!(db.list_games().expect("list").is_empty());

        // Rescanning the same ROM path should be skipped via ignored_paths
        db.upsert_scanned_games(&scanned).expect("upsert ignored");
        assert!(db.list_games().expect("list after ignored rescan").is_empty());

        // Clear all games works cleanly
        let g2 = vec![ScannedGame {
            id: "g2".into(),
            title: "Other".into(),
            console: Console::Ps4,
            rom_path: PathBuf::from("C:/Games/PS4/Other.pkg"),
            cover_path: None,
        }];
        db.upsert_scanned_games(&g2).expect("upsert g2");
        assert_eq!(db.list_games().expect("list g2").len(), 1);
        db.clear_all_games().expect("clear all");
        assert!(db.list_games().expect("list after clear").is_empty());
    }
}
