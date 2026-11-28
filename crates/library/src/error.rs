use thiserror::Error;

/// Errors returned by the game library database and scanner.
#[derive(Debug, Error)]
pub enum LibraryError {
    #[error("SQLite error: {0}")]
    Sqlite(#[from] rusqlite::Error),

    #[error("I/O error: {0}")]
    Io(#[from] std::io::Error),

    #[error("Unknown console identifier in database: {0}")]
    UnknownConsole(String),

    #[error("Game not found: {0}")]
    GameNotFound(String),
}
