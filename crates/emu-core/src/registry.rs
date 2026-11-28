// Copyright (c) 2026 JOJIN JOHN. All rights reserved. See LICENSE.
use crate::{Console, CoreError, EmulatorCore, Game, LaunchConfig};
use std::process::Child;
use std::sync::Arc;

/// Central registry mapping consoles to their active [`EmulatorCore`].
#[derive(Default)]
pub struct Registry {
    cores: Vec<Arc<dyn EmulatorCore>>,
}

impl Registry {
    /// Creates an empty emulator registry.
    pub fn new() -> Self {
        Self { cores: Vec::new() }
    }

    /// Registers a core. If a core with the same `id` already exists, it is replaced.
    pub fn register(&mut self, core: Arc<dyn EmulatorCore>) {
        if let Some(existing) = self.cores.iter_mut().find(|c| c.id() == core.id()) {
            *existing = core;
        } else {
            self.cores.push(core);
        }
    }

    /// Removes a core by its identifier.
    pub fn unregister(&mut self, id: &str) {
        self.cores.retain(|c| c.id() != id);
    }

    /// Returns all registered cores.
    pub fn cores(&self) -> &[Arc<dyn EmulatorCore>] {
        &self.cores
    }

    /// Finds the first registered core that supports `console`, preferring available ones.
    pub fn get_for_console(&self, console: Console) -> Option<Arc<dyn EmulatorCore>> {
        self.cores
            .iter()
            .find(|c| c.supported_consoles().contains(&console) && c.is_available())
            .or_else(|| {
                self.cores
                    .iter()
                    .find(|c| c.supported_consoles().contains(&console))
            })
            .cloned()
    }

    /// Resolves the core for `game.console` and launches `game`.
    pub fn launch_game(&self, game: &Game, config: &LaunchConfig) -> Result<Child, CoreError> {
        let core = self
            .get_for_console(game.console)
            .ok_or(CoreError::NoCoreForConsole(game.console))?;
        core.launch(game, config)
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::ExternalCore;
    use std::path::PathBuf;

    #[test]
    fn registry_replaces_core_with_same_id() {
        let mut reg = Registry::new();
        reg.register(Arc::new(ExternalCore::new(
            "shadps4",
            "shadPS4",
            vec![Console::Ps4],
            None,
            vec![],
        )));
        reg.register(Arc::new(ExternalCore::new(
            "shadps4",
            "shadPS4 Updated",
            vec![Console::Ps4, Console::Ps5],
            Some(PathBuf::from("C:/emu/shadps4.exe")),
            vec![],
        )));

        assert_eq!(reg.cores().len(), 1);
        let core = reg.get_for_console(Console::Ps5).expect("ps5 core");
        assert_eq!(core.name(), "shadPS4 Updated");
    }
}
