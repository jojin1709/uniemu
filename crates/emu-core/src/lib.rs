// Copyright (c) 2026 JOJIN JOHN. All rights reserved. See LICENSE.
pub mod console;
pub mod error;
pub mod external;
pub mod game;
pub mod registry;

pub use console::Console;
pub use error::CoreError;
pub use external::{substitute_args, ExternalCore};
pub use game::{Compatibility, Game, LaunchConfig};
pub use registry::Registry;

use std::path::Path;
use std::process::{Child, Command};

/// Abstraction over an emulator backend (external process or future native core).
///
/// Native cores (e.g., future PS5 / Xbox Series dynamic libraries) can implement
/// this trait directly and be registered into [`Registry`] alongside [`ExternalCore`].
pub trait EmulatorCore: Send + Sync {
    /// Unique identifier for this core (e.g., `"shadps4"`, `"xenia"`).
    fn id(&self) -> &str;

    /// Human-readable name shown in the Emulators screen.
    fn name(&self) -> &str;

    /// Consoles supported by this core.
    fn supported_consoles(&self) -> &[Console];

    /// Whether the core is currently ready to launch games.
    fn is_available(&self) -> bool;

    /// Path to the emulator executable, if this is an external process core.
    fn executable_path(&self) -> Option<&Path>;

    /// Builds the process [`Command`] for launching `game` with `config`.
    fn build_command(&self, game: &Game, config: &LaunchConfig) -> Result<Command, CoreError>;

    /// Launches `game` and returns the spawned child process handle.
    fn launch(&self, game: &Game, config: &LaunchConfig) -> Result<Child, CoreError>;
}
