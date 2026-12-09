//! The official board catalogue: 39 profiles researched against Raspberry Pi's own
//! documentation on 26 November 2026. Memory sizes, revisions and kits share a profile.

use serde::Serialize;

/// When the catalogue was last checked against the official documentation.
pub const RESEARCHED_ON: &str = "2026-11-26";

#[derive(Debug, Clone, Copy, PartialEq, Eq, Serialize)]
#[serde(rename_all = "snake_case")]
pub enum Family {
    Computer,
    Zero,
    Keyboard,
    ComputeModule,
    Pico,
}

impl Family {
    pub const ALL: [Self; 5] = [
        Self::Computer,
        Self::Zero,
        Self::Keyboard,
        Self::ComputeModule,
        Self::Pico,
    ];

    pub const fn label(self) -> &'static str {
        match self {
            Self::Computer => "Pi computers",
            Self::Zero => "Pi Zero",
            Self::Keyboard => "Keyboard computers",
            Self::ComputeModule => "Compute Modules",
            Self::Pico => "Pico boards",
        }
    }
}

/// How Sovra reaches the board. A Pico uses USB. Every other family runs
/// Raspberry Pi OS and is reached over the network.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum Connection {
    Network,
    Usb,
}

#[derive(Debug, Clone, Copy, PartialEq, Eq, Serialize)]
pub struct Board {
    pub id: &'static str,
    pub name: &'static str,
    pub family: Family,
    pub note: &'static str,
    pub source: &'static str,
}

pub const BOARDS: &[Board] = &[
    Board {
        id: "cm-4s-lite",
        name: "Raspberry Pi Compute Module 4S Lite",
        family: Family::ComputeModule,
        note: "Requires a compatible carrier board and external system storage.",
        source: "https://www.raspberrypi.com/news/new-memory-variants-for-the-raspberry-pi-compute-module-family/",
    },
    Board {
        id: "zero-2-wh",
        name: "Raspberry Pi Zero 2 WH",
        family: Family::Zero,
        note: "Zero 2 W with fitted pins. The same network setup as Zero 2 W.",
        source: "https://www.raspberrypi.com/news/what-can-you-build-with-raspberry-pi-zero/",
    },
    Board {
        id: "pi-5",
        name: "Raspberry Pi 5",
        family: Family::Computer,
        note: "All versions: 1GB, 2GB, 4GB, 8GB and 16GB of memory. Use the recommended USB-C supply.",
        source: "https://www.raspberrypi.com/documentation/computers/sbcs.html",
    },
    Board {
        id: "pi-4-b",
        name: "Raspberry Pi 4 Model B",
        family: Family::Computer,
        note: "All revisions and memory sizes: 1GB, 2GB, 3GB, 4GB and 8GB.",
        source: "https://www.raspberrypi.com/documentation/computers/sbcs.html",
    },
    Board {
        id: "pi-3-b-plus",
        name: "Raspberry Pi 3 Model B+",
        family: Family::Computer,
        note: "Built-in Wi-Fi and wired networking.",
        source: "https://www.raspberrypi.com/documentation/computers/sbcs.html",
    },
    Board {
        id: "pi-3-b",
        name: "Raspberry Pi 3 Model B",
        family: Family::Computer,
        note: "Built-in Wi-Fi and wired networking.",
        source: "https://www.raspberrypi.com/documentation/computers/sbcs.html",
    },
    Board {
        id: "pi-3-a-plus",
        name: "Raspberry Pi 3 Model A+",
        family: Family::Computer,
        note: "Wi-Fi; no built-in network cable socket.",
        source: "https://www.raspberrypi.com/documentation/computers/sbcs.html",
    },
    Board {
        id: "pi-2-b",
        name: "Raspberry Pi 2 Model B",
        family: Family::Computer,
        note: "All revisions; choose the matching system in Imager. Wired network or USB Wi-Fi.",
        source: "https://www.raspberrypi.com/documentation/computers/sbcs.html",
    },
    Board {
        id: "pi-1-b-plus",
        name: "Raspberry Pi 1 Model B+",
        family: Family::Computer,
        note: "An older computer. Wired network or USB Wi-Fi.",
        source: "https://www.raspberrypi.com/documentation/computers/sbcs.html",
    },
    Board {
        id: "pi-1-a-plus",
        name: "Raspberry Pi 1 Model A+",
        family: Family::Computer,
        note: "Both 256MB and 512MB versions. A USB network adapter is needed.",
        source: "https://www.raspberrypi.com/documentation/computers/sbcs.html",
    },
    Board {
        id: "pi-1-b",
        name: "Raspberry Pi 1 Model B",
        family: Family::Computer,
        note: "Original board, all revisions and 256MB or 512MB versions. Wired network or USB Wi-Fi; 26-pin header.",
        source: "https://www.raspberrypi.com/documentation/computers/sbcs.html",
    },
    Board {
        id: "pi-1-a",
        name: "Raspberry Pi 1 Model A",
        family: Family::Computer,
        note: "Original board. A USB network adapter is needed; 26-pin header.",
        source: "https://www.raspberrypi.com/documentation/computers/sbcs.html",
    },
    Board {
        id: "zero-2-w",
        name: "Raspberry Pi Zero 2 W",
        family: Family::Zero,
        note: "Wi-Fi; also covers boards sold with fitted pins.",
        source: "https://www.raspberrypi.com/documentation/computers/zero.html",
    },
    Board {
        id: "zero-wh",
        name: "Raspberry Pi Zero WH",
        family: Family::Zero,
        note: "Wi-Fi and fitted pins.",
        source: "https://www.raspberrypi.com/documentation/computers/zero.html",
    },
    Board {
        id: "zero-w",
        name: "Raspberry Pi Zero W",
        family: Family::Zero,
        note: "Wi-Fi; pins may need fitting for wired projects.",
        source: "https://www.raspberrypi.com/documentation/computers/zero.html",
    },
    Board {
        id: "zero",
        name: "Raspberry Pi Zero",
        family: Family::Zero,
        note: "All revisions. No built-in Wi-Fi; needs a USB network adapter.",
        source: "https://www.raspberrypi.com/documentation/computers/zero.html",
    },
    Board {
        id: "pi-500-plus",
        name: "Raspberry Pi 500+",
        family: Family::Keyboard,
        note: "A keyboard computer with Raspberry Pi OS on its internal drive. All regional layouts and desktop kits.",
        source: "https://www.raspberrypi.com/documentation/computers/keyboard-computers.html",
    },
    Board {
        id: "pi-500",
        name: "Raspberry Pi 500",
        family: Family::Keyboard,
        note: "A computer inside a keyboard. Includes unit and desktop-kit editions.",
        source: "https://www.raspberrypi.com/documentation/computers/keyboard-computers.html",
    },
    Board {
        id: "pi-400",
        name: "Raspberry Pi 400",
        family: Family::Keyboard,
        note: "A computer inside a keyboard. Includes unit and desktop-kit editions.",
        source: "https://www.raspberrypi.com/documentation/computers/keyboard-computers.html",
    },
    Board {
        id: "cm-5",
        name: "Raspberry Pi Compute Module 5",
        family: Family::ComputeModule,
        note: "Requires a compatible carrier board. Covers available memory, storage and wireless options.",
        source: "https://www.raspberrypi.com/documentation/computers/compute-module.html",
    },
    Board {
        id: "cm-5-lite",
        name: "Raspberry Pi Compute Module 5 Lite",
        family: Family::ComputeModule,
        note: "No built-in system storage. Requires a compatible carrier board and storage.",
        source: "https://www.raspberrypi.com/documentation/computers/compute-module.html",
    },
    Board {
        id: "cm-4",
        name: "Raspberry Pi Compute Module 4",
        family: Family::ComputeModule,
        note: "Requires a compatible carrier board. Covers available memory, storage and wireless options.",
        source: "https://www.raspberrypi.com/documentation/computers/compute-module.html",
    },
    Board {
        id: "cm-4-lite",
        name: "Raspberry Pi Compute Module 4 Lite",
        family: Family::ComputeModule,
        note: "No built-in system storage. Requires a compatible carrier board and storage.",
        source: "https://www.raspberrypi.com/documentation/computers/compute-module.html",
    },
    Board {
        id: "cm-4s",
        name: "Raspberry Pi Compute Module 4S",
        family: Family::ComputeModule,
        note: "Requires a compatible carrier board. Covers available memory, storage and wireless options.",
        source: "https://www.raspberrypi.com/documentation/computers/compute-module.html",
    },
    Board {
        id: "cm-3-plus",
        name: "Raspberry Pi Compute Module 3+",
        family: Family::ComputeModule,
        note: "Requires a compatible carrier board. Covers available memory, storage and wireless options.",
        source: "https://www.raspberrypi.com/documentation/computers/compute-module.html",
    },
    Board {
        id: "cm-3-plus-lite",
        name: "Raspberry Pi Compute Module 3+ Lite",
        family: Family::ComputeModule,
        note: "No built-in system storage. Requires a compatible carrier board and storage.",
        source: "https://www.raspberrypi.com/documentation/computers/compute-module.html",
    },
    Board {
        id: "cm-3",
        name: "Raspberry Pi Compute Module 3",
        family: Family::ComputeModule,
        note: "Requires a compatible carrier board. Covers available memory, storage and wireless options.",
        source: "https://www.raspberrypi.com/documentation/computers/compute-module.html",
    },
    Board {
        id: "cm-3-lite",
        name: "Raspberry Pi Compute Module 3 Lite",
        family: Family::ComputeModule,
        note: "No built-in system storage. Requires a compatible carrier board and storage.",
        source: "https://www.raspberrypi.com/documentation/computers/compute-module.html",
    },
    Board {
        id: "cm-1",
        name: "Raspberry Pi Compute Module 1",
        family: Family::ComputeModule,
        note: "Requires a compatible carrier board. Covers available memory, storage and wireless options.",
        source: "https://www.raspberrypi.com/documentation/computers/compute-module.html",
    },
    Board {
        id: "cm-zero",
        name: "Raspberry Pi Compute Module Zero",
        family: Family::ComputeModule,
        note: "Requires a compatible carrier board. Covers available memory, storage and wireless options.",
        source: "https://www.raspberrypi.com/products/compute-module-zero/",
    },
    Board {
        id: "cm-zero-lite",
        name: "Raspberry Pi Compute Module Zero Lite",
        family: Family::ComputeModule,
        note: "No built-in system storage. Requires a compatible carrier board and storage.",
        source: "https://www.raspberrypi.com/products/compute-module-zero/",
    },
    Board {
        id: "pico-2-w-headers",
        name: "Raspberry Pi Pico 2 W with headers",
        family: Family::Pico,
        note: "Wireless Pico 2 with fitted pins. Sometimes sold as Pico 2 WH.",
        source: "https://www.raspberrypi.com/documentation/microcontrollers/pico-series.html",
    },
    Board {
        id: "pico-2-w",
        name: "Raspberry Pi Pico 2 W",
        family: Family::Pico,
        note: "Wireless Pico 2; connects to Sovra by USB.",
        source: "https://www.raspberrypi.com/documentation/microcontrollers/pico-series.html",
    },
    Board {
        id: "pico-2-headers",
        name: "Raspberry Pi Pico 2 with headers",
        family: Family::Pico,
        note: "Pico 2 with fitted pins. Sometimes sold as Pico 2 H.",
        source: "https://www.raspberrypi.com/documentation/microcontrollers/pico-series.html",
    },
    Board {
        id: "pico-2",
        name: "Raspberry Pi Pico 2",
        family: Family::Pico,
        note: "USB microcontroller; does not run Raspberry Pi OS.",
        source: "https://www.raspberrypi.com/documentation/microcontrollers/pico-series.html",
    },
    Board {
        id: "pico-wh",
        name: "Raspberry Pi Pico WH",
        family: Family::Pico,
        note: "Wireless Pico with fitted pins.",
        source: "https://www.raspberrypi.com/documentation/microcontrollers/pico-series.html",
    },
    Board {
        id: "pico-w",
        name: "Raspberry Pi Pico W",
        family: Family::Pico,
        note: "Wireless Pico; connects to Sovra by USB.",
        source: "https://www.raspberrypi.com/documentation/microcontrollers/pico-series.html",
    },
    Board {
        id: "pico-h",
        name: "Raspberry Pi Pico H",
        family: Family::Pico,
        note: "Pico with fitted pins.",
        source: "https://www.raspberrypi.com/documentation/microcontrollers/pico-series.html",
    },
    Board {
        id: "pico",
        name: "Raspberry Pi Pico",
        family: Family::Pico,
        note: "USB microcontroller; does not run Raspberry Pi OS.",
        source: "https://www.raspberrypi.com/documentation/microcontrollers/pico-series.html",
    },
];

pub fn board(id: &str) -> Option<&'static Board> {
    BOARDS.iter().find(|board| board.id == id)
}

/// Words that don't tell boards apart.
const FILLER: &[&str] = &[
    "the",
    "a",
    "my",
    "raspberry",
    "rpi",
    "pi",
    "board",
    "for",
    "of",
    "gpio",
    "pins",
    "pinout",
];

/// The best catalogue match for everyday words ("the Pi Pico", "pi 4"): an exact id, else
/// the board whose name contains the query's words in order. Words in between are allowed,
/// so "pi 1 b" is the original Model B, not the Model B+. The name with the fewest other
/// words wins, so "pi 4" is the Pi 4 Model B and not the Pi 400.
pub fn find_board(query: &str) -> Option<&'static Board> {
    let lowered = query.trim().to_lowercase();
    if let Some(board) = board(&lowered) {
        return Some(board);
    }
    let wanted: Vec<&str> = words(&lowered).collect();
    if wanted.is_empty() {
        return None;
    }
    BOARDS
        .iter()
        .filter_map(|board| {
            let name = board.name.to_lowercase();
            let have: Vec<&str> = words(&name).collect();
            let found = contains_in_order(&have, &wanted);
            // Fewest other words first, then the shorter name: "Zero 2 W" before
            // "Zero 2 WH", "Pi 4 Model B" before "Compute Module 4". Never catalogue order.
            found.then_some(((have.len(), board.name.len()), board))
        })
        .min_by_key(|(rank, _)| *rank)
        .map(|(_, board)| board)
}

/// `wanted` appears in `have` in order. Other words may sit between them.
fn contains_in_order(have: &[&str], wanted: &[&str]) -> bool {
    let mut rest = wanted;
    for word in have {
        if rest.first() == Some(word) {
            rest = &rest[1..];
            if rest.is_empty() {
                return true;
            }
        }
    }
    false
}

fn words(text: &str) -> impl Iterator<Item = &str> {
    text.split(|c: char| c.is_whitespace() || matches!(c, ',' | '.' | '?' | '!' | '-' | '_'))
        .filter(|word| !word.is_empty() && !FILLER.contains(word))
}

impl Board {
    /// Pico boards connect by USB. Computers, Zeros, keyboard computers and Compute
    /// Modules connect over the network once they are running.
    pub const fn connection(self) -> Connection {
        match self.family {
            Family::Pico => Connection::Usb,
            Family::Computer | Family::Zero | Family::Keyboard | Family::ComputeModule => {
                Connection::Network
            }
        }
    }

    /// Firmware cannot tell fitted headers or Lite storage apart, so several profiles
    /// can match one reported model.
    pub fn matches_device_model(&self, model: &str) -> bool {
        let model = model
            .trim()
            .trim_end_matches('\0')
            .split(" Rev ")
            .next()
            .unwrap_or("")
            .split(" with ")
            .next()
            .unwrap_or("");
        let expected = match self.id {
            "pi-1-a" => "Raspberry Pi Model A",
            "pi-1-b" => "Raspberry Pi Model B",
            "pi-1-a-plus" => "Raspberry Pi Model A Plus",
            "pi-1-b-plus" => "Raspberry Pi Model B Plus",
            "pi-5" => "Raspberry Pi 5 Model B",
            "zero-wh" => "Raspberry Pi Zero W",
            "zero-2-wh" => "Raspberry Pi Zero 2 W",
            "pico-h" => "Raspberry Pi Pico",
            "pico-wh" => "Raspberry Pi Pico W",
            "pico-2-headers" => "Raspberry Pi Pico 2",
            "pico-2-w-headers" => "Raspberry Pi Pico 2 W",
            _ => self.name.strip_suffix(" Lite").unwrap_or(self.name),
        };
        model.replace('+', " Plus") == expected.replace('+', " Plus")
            || (self.id == "cm-1" && model == "Raspberry Pi Compute Module")
    }
}

/// The profile for a model string such as `/proc/device-tree/model` reports. Of several
/// matches the plainest (shortest id) wins: "zero-w" over "zero-wh", "cm-4" over "cm-4-lite".
pub fn board_from_model(model: &str) -> Option<&'static Board> {
    BOARDS
        .iter()
        .filter(|board| board.matches_device_model(model))
        .min_by_key(|board| board.id.len())
}

#[cfg(test)]
mod tests {
    use super::*;

    fn id(query: &str) -> Option<&'static str> {
        find_board(query).map(|board| board.id)
    }

    #[test]
    fn the_catalogue_has_every_researched_profile_once() {
        use std::collections::BTreeMap;

        // The shipped catalogue is `BOARDS`. This table is the check, not a second list
        // the program reads. A missing, duplicate or mis-filed profile fails here.
        let expected: &[(&str, Family, Connection)] = &[
            ("cm-4s-lite", Family::ComputeModule, Connection::Network),
            ("zero-2-wh", Family::Zero, Connection::Network),
            ("pi-5", Family::Computer, Connection::Network),
            ("pi-4-b", Family::Computer, Connection::Network),
            ("pi-3-b-plus", Family::Computer, Connection::Network),
            ("pi-3-b", Family::Computer, Connection::Network),
            ("pi-3-a-plus", Family::Computer, Connection::Network),
            ("pi-2-b", Family::Computer, Connection::Network),
            ("pi-1-b-plus", Family::Computer, Connection::Network),
            ("pi-1-a-plus", Family::Computer, Connection::Network),
            ("pi-1-b", Family::Computer, Connection::Network),
            ("pi-1-a", Family::Computer, Connection::Network),
            ("zero-2-w", Family::Zero, Connection::Network),
            ("zero-wh", Family::Zero, Connection::Network),
            ("zero-w", Family::Zero, Connection::Network),
            ("zero", Family::Zero, Connection::Network),
            ("pi-500-plus", Family::Keyboard, Connection::Network),
            ("pi-500", Family::Keyboard, Connection::Network),
            ("pi-400", Family::Keyboard, Connection::Network),
            ("cm-5", Family::ComputeModule, Connection::Network),
            ("cm-5-lite", Family::ComputeModule, Connection::Network),
            ("cm-4", Family::ComputeModule, Connection::Network),
            ("cm-4-lite", Family::ComputeModule, Connection::Network),
            ("cm-4s", Family::ComputeModule, Connection::Network),
            ("cm-3-plus", Family::ComputeModule, Connection::Network),
            ("cm-3-plus-lite", Family::ComputeModule, Connection::Network),
            ("cm-3", Family::ComputeModule, Connection::Network),
            ("cm-3-lite", Family::ComputeModule, Connection::Network),
            ("cm-1", Family::ComputeModule, Connection::Network),
            ("cm-zero", Family::ComputeModule, Connection::Network),
            ("cm-zero-lite", Family::ComputeModule, Connection::Network),
            ("pico-2-w-headers", Family::Pico, Connection::Usb),
            ("pico-2-w", Family::Pico, Connection::Usb),
            ("pico-2-headers", Family::Pico, Connection::Usb),
            ("pico-2", Family::Pico, Connection::Usb),
            ("pico-wh", Family::Pico, Connection::Usb),
            ("pico-w", Family::Pico, Connection::Usb),
            ("pico-h", Family::Pico, Connection::Usb),
            ("pico", Family::Pico, Connection::Usb),
        ];
        let mut seen = BTreeMap::new();
        for board in BOARDS {
            assert!(
                seen.insert(board.id, (board.family, board.connection()))
                    .is_none(),
                "duplicate profile {}",
                board.id
            );
            assert!(board.source.starts_with("https://www.raspberrypi.com/"));
            assert_eq!(super::board(board.id), Some(board));
            assert_eq!(find_board(board.id), Some(board));
            let connectors: Vec<_> = board.pin_maps().iter().map(|map| map.id).collect();
            let pins: &[&str] = match board.id {
                "pi-1-b" => &["p1-rev1", "p1-rev2", "p5"],
                "pi-1-a" => &["p1-rev2", "p5"],
                _ => match board.family {
                    Family::ComputeModule => &[],
                    Family::Pico => &["pico"],
                    Family::Computer | Family::Zero | Family::Keyboard => &["j8"],
                },
            };
            assert_eq!(connectors, pins, "{}", board.id);
        }
        let wanted: BTreeMap<_, _> = expected
            .iter()
            .map(|(id, family, connection)| (*id, (*family, *connection)))
            .collect();
        assert_eq!(seen, wanted);
        assert_eq!(BOARDS.len(), 39);
        assert_eq!(find_board("pi 1 b").map(|board| board.id), Some("pi-1-b"));
        assert_eq!(find_board("pi 1 a").map(|board| board.id), Some("pi-1-a"));
        assert_eq!(
            find_board("pi 1 b+").map(|board| board.id),
            Some("pi-1-b-plus")
        );
        for family in Family::ALL {
            assert!(
                BOARDS.iter().any(|board| board.family == family),
                "{family:?}"
            );
        }
    }

    #[test]
    fn everyday_words_pick_the_closest_board() {
        assert_eq!(id("Pi 5"), Some("pi-5"));
        assert_eq!(id("pi 4"), Some("pi-4-b"));
        assert_eq!(id("pi 1 b"), Some("pi-1-b"));
        assert_eq!(id("pi 1 a"), Some("pi-1-a"));
        assert_eq!(id("pi 1 b+"), Some("pi-1-b-plus"));
        assert_eq!(id("Raspberry Pi 400"), Some("pi-400"));
        assert_eq!(id("the Pi Pico"), Some("pico"));
        assert_eq!(id("pico w"), Some("pico-w"));
        assert_eq!(id("Pico 2 W"), Some("pico-2-w"));
        assert_eq!(id("zero 2"), Some("zero-2-w"));
        assert_eq!(id("pi zero w"), Some("zero-w"));
        assert_eq!(id("Pi 500+"), Some("pi-500-plus"));
        assert_eq!(id("pi 3 model b+"), Some("pi-3-b-plus"));
        assert_eq!(id("compute module 4"), Some("cm-4"));
        assert_eq!(id("GPIO pins for my Pi 4?"), Some("pi-4-b"));
    }

    #[test]
    fn ids_match_exactly_and_unknown_words_find_nothing() {
        assert_eq!(id("pi-3-b-plus"), Some("pi-3-b-plus"));
        assert_eq!(id("PICO-2-W-HEADERS"), Some("pico-2-w-headers"));
        assert_eq!(id(""), None);
        assert_eq!(id("raspberry pi"), None);
        assert_eq!(id("arduino uno"), None);
        assert_eq!(id("pi 9"), None);
    }

    #[test]
    fn reported_models_find_their_profile() {
        let found = |model: &str| board_from_model(model).map(|board| board.id);
        assert_eq!(found("Raspberry Pi 5 Model B Rev 1.0"), Some("pi-5"));
        assert_eq!(found("Raspberry Pi 4 Model B Rev 1.4\0"), Some("pi-4-b"));
        assert_eq!(
            found("Raspberry Pi 3 Model B Plus Rev 1.3"),
            Some("pi-3-b-plus")
        );
        assert_eq!(found("Raspberry Pi Zero 2 W Rev 1.0"), Some("zero-2-w"));
        assert_eq!(found("Raspberry Pi Zero W Rev 1.1"), Some("zero-w"));
        assert_eq!(found("Raspberry Pi 400 Rev 1.0"), Some("pi-400"));
        assert_eq!(found("Raspberry Pi Compute Module 4 Rev 1.0"), Some("cm-4"));
        assert_eq!(found("Raspberry Pi Model B Rev 2"), Some("pi-1-b"));
        assert_eq!(found("Raspberry Pi Compute Module Rev 1.0"), Some("cm-1"));
        assert_eq!(found("laptop"), None);
        let pi5 = board("pi-5").expect("Pi 5");
        assert!(!pi5.matches_device_model("Raspberry Pi 4 Model B Rev 1.2"));
        assert!(
            board("pico-2-w-headers")
                .expect("Pico 2 W")
                .matches_device_model("Raspberry Pi Pico 2 W with RP2350")
        );
    }
}
