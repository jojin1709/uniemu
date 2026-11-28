// Copyright (c) 2026 JOJIN JOHN. All rights reserved. See LICENSE.
use serde::{Deserialize, Serialize};
use std::fmt;

/// Supported console platforms in UniEmu.
#[derive(Debug, Clone, Copy, PartialEq, Eq, Hash, Serialize, Deserialize)]
pub enum Console {
    Ps4,
    Ps5,
    Xbox360,
    XboxOne,
    XboxSeries,
}

impl Console {
    /// Returns all supported consoles in display order.
    pub const fn all() -> &'static [Console] {
        &[
            Console::Ps5,
            Console::Ps4,
            Console::XboxSeries,
            Console::XboxOne,
            Console::Xbox360,
        ]
    }

    /// Plain-text display name for UI badges and filters.
    pub const fn display_name(self) -> &'static str {
        match self {
            Console::Ps4 => "PS4",
            Console::Ps5 => "PS5",
            Console::Xbox360 => "Xbox 360",
            Console::XboxOne => "Xbox One",
            Console::XboxSeries => "Xbox Series",
        }
    }

    /// Stable lowercase identifier used in SQLite and JSON settings.
    pub const fn short_id(self) -> &'static str {
        match self {
            Console::Ps4 => "ps4",
            Console::Ps5 => "ps5",
            Console::Xbox360 => "xbox360",
            Console::XboxOne => "xboxone",
            Console::XboxSeries => "xboxseries",
        }
    }

    /// Parses a console from its stable identifier or common alias.
    pub fn from_id(s: &str) -> Option<Console> {
        match s.trim().to_ascii_lowercase().as_str() {
            "ps4" | "playstation 4" | "playstation4" => Some(Console::Ps4),
            "ps5" | "playstation 5" | "playstation5" => Some(Console::Ps5),
            "xbox360" | "xbox 360" | "x360" => Some(Console::Xbox360),
            "xboxone" | "xbox one" | "xbone" => Some(Console::XboxOne),
            "xboxseries" | "xbox series" | "xbox series x" | "xbox series s" | "xsx" => {
                Some(Console::XboxSeries)
            }
            _ => None,
        }
    }
}

impl fmt::Display for Console {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        f.write_str(self.display_name())
    }
}
