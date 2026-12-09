//! Connector facts: the 40-pin header, the original 26-pin P1 (both revisions), the P5
//! pads and the Pico edge. Verified against the official 40-pin layout, the Pico board
//! layouts and GPIO Zero's maintained legacy connector data.

use std::fmt::Write as _;

use serde::Serialize;

use crate::boards::{Board, Family};

#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum PinKind {
    Gpio(u8),
    Power(&'static str),
    Ground,
    Reserved(u8),
    Control(&'static str),
}

impl PinKind {
    /// A one-word class for drawings and JSON.
    pub const fn class(self) -> &'static str {
        match self {
            Self::Gpio(_) => "gpio",
            Self::Power(_) => "power",
            Self::Ground => "ground",
            Self::Reserved(_) | Self::Control(_) => "other",
        }
    }
}

#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub struct Pin {
    pub physical: u8,
    pub kind: PinKind,
}

impl Pin {
    pub fn label(self) -> String {
        match self.kind {
            PinKind::Gpio(number) => format!("GPIO {number}"),
            PinKind::Power(name) => format!("{name} power"),
            PinKind::Control(name) => name.into(),
            PinKind::Ground => "Ground".into(),
            PinKind::Reserved(number) => format!("ID / GPIO {number}"),
        }
    }

    pub fn description(self) -> String {
        let detail = match self.kind {
            PinKind::Gpio(number) => format!(
                "Digital input/output. Use {number} in code, not {}. Use 3.3 V signals; do not connect 5 V.",
                self.physical
            ),
            PinKind::Power("VBUS") => "USB supply connection, nominally 5 V, not a programmable GPIO. Do not connect it to a GPIO signal.".into(),
            PinKind::Power("VSYS") => "System power input, not a programmable GPIO. Follow the Pico power-supply guide before using an external supply.".into(),
            PinKind::Power("3V3 OUT") => "Regulated 3.3 V output, not a programmable GPIO. Check the board's supply limits before powering other parts.".into(),
            PinKind::Power(_) => "Power connection, not a programmable GPIO. Follow this board's power instructions; do not treat it as a signal pin.".into(),
            PinKind::Ground => "Ground is the shared return path for your circuit, not a programmable GPIO.".into(),
            PinKind::Reserved(_) => "Reserved for add-on board identification. Leave this out of beginner projects.".into(),
            PinKind::Control(_) => "Board control or analogue reference, not a general-purpose output. Leave this out of beginner projects.".into(),
        };
        format!(
            "Physical pin {} · {}. {detail}",
            self.physical,
            self.label()
        )
    }
}

#[derive(Debug, Clone)]
pub struct PinMap {
    pub id: &'static str,
    pub title: &'static str,
    pub orientation: &'static str,
    pub rows: Vec<[Pin; 2]>,
}

impl PinMap {
    pub fn pins(&self) -> impl Iterator<Item = Pin> + '_ {
        self.rows.iter().flatten().copied()
    }
}

/// One pin as JSON, for the `pinout` tool.
#[derive(Debug, Serialize)]
pub struct PinFacts {
    pub physical: u8,
    pub label: String,
    pub kind: &'static str,
    #[serde(skip_serializing_if = "Option::is_none")]
    pub gpio: Option<u8>,
    #[serde(skip_serializing_if = "Option::is_none")]
    pub function: Option<&'static str>,
}

impl PinFacts {
    pub fn new(map_id: &str, pin: Pin) -> Self {
        Self {
            physical: pin.physical,
            label: pin.label(),
            kind: pin.kind.class(),
            gpio: match pin.kind {
                PinKind::Gpio(number) => Some(number),
                _ => None,
            },
            function: pin_function(map_id, pin.kind),
        }
    }
}

use PinKind::{Control as C, Gpio as G, Ground as N, Power as P, Reserved as R};

const HEADER: [PinKind; 40] = [
    P("3.3 V"),
    P("5 V"),
    G(2),
    P("5 V"),
    G(3),
    N,
    G(4),
    G(14),
    N,
    G(15),
    G(17),
    G(18),
    G(27),
    N,
    G(22),
    G(23),
    P("3.3 V"),
    G(24),
    G(10),
    N,
    G(9),
    G(25),
    G(11),
    G(8),
    N,
    G(7),
    R(0),
    R(1),
    G(5),
    N,
    G(6),
    G(12),
    G(13),
    N,
    G(19),
    G(16),
    G(26),
    G(20),
    N,
    G(21),
];

const PICO: [PinKind; 40] = [
    G(0),
    G(1),
    N,
    G(2),
    G(3),
    G(4),
    G(5),
    N,
    G(6),
    G(7),
    G(8),
    G(9),
    N,
    G(10),
    G(11),
    G(12),
    G(13),
    N,
    G(14),
    G(15),
    G(16),
    G(17),
    N,
    G(18),
    G(19),
    G(20),
    G(21),
    N,
    G(22),
    C("RUN"),
    G(26),
    G(27),
    N,
    G(28),
    C("ADC_VREF"),
    P("3V3 OUT"),
    C("3V3_EN"),
    N,
    P("VSYS"),
    P("VBUS"),
];

/// Odd pins on the left, even pins on the right: how the classic headers are numbered.
fn paired(pins: &[PinKind]) -> Vec<[Pin; 2]> {
    (1_u8..)
        .step_by(2)
        .zip(pins.as_chunks::<2>().0)
        .map(|(physical, pair)| {
            [
                Pin {
                    physical,
                    kind: pair[0],
                },
                Pin {
                    physical: physical + 1,
                    kind: pair[1],
                },
            ]
        })
        .collect()
}

fn header(id: &'static str, title: &'static str, count: usize, revision_one: bool) -> PinMap {
    let mut pins = HEADER;
    if revision_one {
        pins[2] = G(0);
        pins[4] = G(1);
        pins[12] = G(21);
    }
    PinMap {
        id,
        title,
        orientation: "Numbered connector view, not a picture of your board. Find the board's pin 1 marking (a square pad) before wiring; odd pins are on one row, even pins on the other.",
        rows: paired(&pins[..count]),
    }
}

fn legacy_extra() -> PinMap {
    PinMap {
        id: "p5",
        title: "P5 auxiliary pads · revision 2 only",
        orientation: "A separate, usually unpopulated 8-pin connector, not an extension of P1. Confirm P5 pin 1 from the board schematic; beginners should use P1.",
        rows: paired(&[P("5 V"), P("3.3 V"), G(28), G(29), G(30), G(31), N, N]),
    }
}

fn pico() -> PinMap {
    PinMap {
        id: "pico",
        title: "Pico edge pins · all Pico and Pico 2 variants",
        orientation: "Top view with USB at the top: pin 1 is upper left, pin 40 upper right. GPIO 26–28 are also analogue inputs; pin 33 is analogue ground. Debug pads are separate.",
        rows: (1_u8..=20)
            .map(|physical| {
                [
                    Pin {
                        physical,
                        kind: PICO[usize::from(physical - 1)],
                    },
                    Pin {
                        physical: 41 - physical,
                        kind: PICO[usize::from(40 - physical)],
                    },
                ]
            })
            .collect(),
    }
}

/// Every distinct connector, for drawings that don't belong to one board.
pub fn all_maps() -> Vec<PinMap> {
    vec![
        header("j8", "40-pin GPIO connector", 40, false),
        header("p1-rev1", "P1 · Model B revision 1", 26, true),
        header("p1-rev2", "P1 · Model B revision 2 and Model A", 26, false),
        legacy_extra(),
        pico(),
    ]
}

/// The physical pin of a GPIO code number on the 40-pin header, for plain summaries.
pub fn physical_on_header(gpio: u32) -> Option<u8> {
    let gpio = u8::try_from(gpio).ok()?;
    (1_u8..)
        .zip(HEADER)
        .find_map(|(physical, kind)| (kind == G(gpio)).then_some(physical))
}

/// Which boards use each connector, in plain words, for the shared drawings.
pub fn used_by(map_id: &str) -> &'static str {
    match map_id {
        "j8" => {
            "Pi 5, Pi 4, Pi 3, Pi 2, Pi 1 A+/B+, every Pi Zero and the 400/500 keyboards. Keyboard models have it at the back, rotated."
        }
        "p1-rev1" => "The original Raspberry Pi 1 Model B, board revision 1.",
        "p1-rev2" => {
            "The original Raspberry Pi 1 Model B revision 2 and the original Model A (not A+)."
        }
        "p5" => "The original Model B revision 2 and Model A: extra pads beside P1.",
        "pico" => "Pico, Pico H, Pico W, Pico WH, Pico 2 and Pico 2 W, with or without headers.",
        _ => "",
    }
}

impl Board {
    pub fn pin_maps(&self) -> Vec<PinMap> {
        match self.family {
            Family::ComputeModule => Vec::new(),
            Family::Pico => vec![pico()],
            Family::Computer if self.id == "pi-1-b" => vec![
                header("p1-rev1", "P1 · Model B revision 1", 26, true),
                header("p1-rev2", "P1 · Model B revision 2", 26, false),
                legacy_extra(),
            ],
            Family::Computer if self.id == "pi-1-a" => vec![
                header("p1-rev2", "P1 · original Model A", 26, false),
                legacy_extra(),
            ],
            Family::Computer | Family::Zero | Family::Keyboard => {
                vec![header("j8", "40-pin GPIO connector", 40, false)]
            }
        }
    }

    pub fn gpio_note(&self) -> &'static str {
        match self.family {
            Family::ComputeModule => {
                "GPIO is brought out through the module's connectors to a carrier board. The module name alone cannot identify the carrier's socket positions or voltage configuration. Read the exact carrier's schematic and pin labels before wiring. CM4IO and CM5IO have a 40-pin header; CMIO/CMIO3 and custom carriers have different layouts. A standard Pi map must not be assumed."
            }
            Family::Pico => {
                "There are 40 edge positions, including 26 GPIOs. GPIO 23–25 and 29 are not external edge pins. Wireless boards drive their built-in light differently; use Pin('LED') for that light. Boards without fitted headers need suitable connections before breadboard projects."
            }
            Family::Keyboard => {
                "The GPIO connector is at the back of the keyboard and rotated relative to classic boards. Use the printed pin 1 and pin 40 markings, not the screen's left/right orientation."
            }
            Family::Zero => {
                "The connector follows the 40-pin Pi layout. Some Zero versions have holes without fitted pins; check your actual board before planning a breadboard project."
            }
            Family::Computer if self.id == "pi-1-b" => {
                "Check the original Model B's board revision first. Physical pins 3, 5 and 13 change between revision 1 and revision 2. Both P1 maps are shown; P5 exists only on revision 2. Do not choose a revision from memory capacity alone."
            }
            Family::Computer if self.id == "pi-1-a" => {
                "This original Model A has a 26-pin P1 connector and separate P5 pads. It is not the 40-pin Model A+."
            }
            Family::Computer => {
                "This is the standard 40-pin connector. Physical pin 11 is GPIO 17 in code. Pins 27 and 28 are reserved for add-on board identification. I2C uses GPIO 2/3, the usual UART uses 14/15, and SPI0 uses 7–11; enabled functions and attached hardware can already own these pins."
            }
        }
    }

    pub const fn gpio_source(&self) -> &'static str {
        match self.family {
            Family::Pico => {
                "https://www.raspberrypi.com/documentation/microcontrollers/pico-series.html#board-layout"
            }
            Family::ComputeModule => {
                "https://www.raspberrypi.com/documentation/computers/compute-module.html"
            }
            Family::Computer | Family::Zero | Family::Keyboard => {
                "https://www.raspberrypi.com/documentation/computers/raspberry-pi.html#gpio"
            }
        }
    }

    /// The pin map as Markdown tables, for people reading in a terminal or chat.
    pub fn gpio_guide(&self) -> String {
        let mut text = format!(
            "# {} · GPIO pins\n\nReference map, not live pin readings.\n\n{}\n\nPower off before changing wires. Use 3.3 V GPIO signals; never connect 5 V or a motor directly to a GPIO. An LED needs a series resistor.\n",
            self.name,
            self.gpio_note()
        );
        for map in self.pin_maps() {
            let _ = write!(
                text,
                "\n## {}\n\n{}\n\n| Physical pin | Function | Physical pin | Function |\n| --- | --- | --- | --- |\n",
                map.title, map.orientation
            );
            for [left, right] in &map.rows {
                let _ = writeln!(
                    text,
                    "| {} | {} | {} | {} |",
                    left.physical,
                    labelled(map.id, *left),
                    right.physical,
                    labelled(map.id, *right)
                );
            }
        }
        let _ = write!(text, "\nOfficial board guide: {}\n", self.gpio_source());
        text
    }
}

fn labelled(map_id: &str, pin: Pin) -> String {
    match pin_function(map_id, pin.kind) {
        Some(function) => format!("{} · {function}", pin.label()),
        None => pin.label(),
    }
}

/// The bus or peripheral a pin usually carries. These are the documented defaults;
/// overlays and attached hardware can move or claim them.
pub fn pin_function(map_id: &str, kind: PinKind) -> Option<&'static str> {
    let PinKind::Gpio(number) = kind else {
        return None;
    };
    match map_id {
        "j8" | "p1-rev1" | "p1-rev2" => header_function(number),
        "pico" => pico_function(number),
        _ => None,
    }
}

fn header_function(number: u8) -> Option<&'static str> {
    Some(match number {
        // GPIO 0/1 only reach the header on the original Model B revision 1.
        0 => "I2C0 SDA",
        1 => "I2C0 SCL",
        2 => "I2C1 SDA",
        3 => "I2C1 SCL",
        7 => "SPI0 CE1",
        8 => "SPI0 CE0",
        9 => "SPI0 MISO",
        10 => "SPI0 MOSI",
        11 => "SPI0 SCLK",
        12 | 18 => "PWM0",
        13 | 19 => "PWM1",
        14 => "UART TX",
        15 => "UART RX",
        _ => return None,
    })
}

/// RP2040 and RP2350 share these defaults for the edge GPIOs.
fn pico_function(number: u8) -> Option<&'static str> {
    Some(match number {
        0 | 12 | 16 => "UART0 TX · I2C0 SDA",
        1 | 13 | 17 => "UART0 RX · I2C0 SCL",
        4 | 8 => "UART1 TX · I2C0 SDA",
        5 | 9 => "UART1 RX · I2C0 SCL",
        20 => "I2C0 SDA",
        21 => "I2C0 SCL",
        2 | 6 | 10 | 14 | 18 | 22 => "I2C1 SDA",
        3 | 7 | 11 | 15 | 19 => "I2C1 SCL",
        26 => "ADC0 · I2C1 SDA",
        27 => "ADC1 · I2C1 SCL",
        28 => "ADC2 · I2C0 SDA",
        _ => return None,
    })
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::boards::{BOARDS, board};

    fn pin(id: &str, map: usize, physical: u8) -> PinKind {
        board(id).expect("board").pin_maps()[map]
            .pins()
            .find(|pin| pin.physical == physical)
            .expect("pin")
            .kind
    }

    #[test]
    fn pin_maps_cover_the_connectors_without_inventing_carrier_wiring() {
        for board in BOARDS {
            let maps = board.pin_maps();
            assert_eq!(maps.is_empty(), board.family == Family::ComputeModule);
            for map in maps {
                let numbers: std::collections::BTreeSet<_> =
                    map.pins().map(|pin| pin.physical).collect();
                assert_eq!(numbers.len(), map.rows.len() * 2);
                assert_eq!(
                    numbers.iter().copied().collect::<Vec<_>>(),
                    (1..=u8::try_from(numbers.len()).expect("small header")).collect::<Vec<_>>()
                );
                for pin in map.pins() {
                    assert_ne!(pin.label(), "");
                    assert!(
                        pin.description()
                            .contains(&format!("Physical pin {}", pin.physical))
                    );
                }
                assert!(!used_by(map.id).is_empty(), "{}", map.id);
            }
            assert!(
                board
                    .gpio_source()
                    .starts_with("https://www.raspberrypi.com/")
            );
            assert!(board.gpio_guide().contains("not live"));
        }
        assert_eq!(pin("pi-5", 0, 11), G(17));
        assert_eq!(pin("pi-5", 0, 2), P("5 V"));
        assert_eq!(pin("pi-5", 0, 27), R(0));
        assert_eq!(pin("pi-1-b", 0, 13), G(21));
        assert_eq!(pin("pi-1-b", 1, 13), G(27));
        assert_eq!(pin("pi-1-b", 0, 3), G(0));
        assert_eq!(pin("pi-1-b", 1, 3), G(2));
        assert_eq!(pin("pi-1-a", 0, 26), G(7));
        assert_eq!(pin("pi-1-a", 1, 3), G(28));
        for id in ["pico", "pico-w", "pico-2", "pico-2-w-headers"] {
            assert_eq!(pin(id, 0, 11), G(8));
            assert_eq!(pin(id, 0, 34), G(28));
            assert_eq!(pin(id, 0, 40), P("VBUS"));
            let map = board(id).expect("pico").pin_maps().remove(0);
            assert_eq!(map.rows[0][1].physical, 40);
            assert_eq!(
                map.pins().filter(|pin| matches!(pin.kind, G(_))).count(),
                26
            );
        }
        assert!(
            board("pi-500")
                .expect("keyboard")
                .gpio_note()
                .contains("rotated")
        );
    }

    #[test]
    fn each_profile_uses_its_family_connector() {
        for board in BOARDS {
            let ids: Vec<_> = board.pin_maps().iter().map(|map| map.id).collect();
            let expected: &[&str] = match board.id {
                // Original computers: 26-pin P1, plus P5 pads. Not the 40-pin header.
                "pi-1-b" => &["p1-rev1", "p1-rev2", "p5"],
                "pi-1-a" => &["p1-rev2", "p5"],
                _ => match board.family {
                    Family::ComputeModule => &[],
                    Family::Pico => &["pico"],
                    Family::Computer | Family::Zero | Family::Keyboard => &["j8"],
                },
            };
            assert_eq!(ids, expected, "{}", board.id);
            if board.id == "pi-5" {
                assert_eq!(board.pin_maps()[0].rows.len(), 20, "40-pin header");
            }
            if board.id == "pi-1-b" {
                assert_eq!(board.pin_maps()[0].rows.len(), 13, "26-pin header");
            }
            if board.family == Family::Pico {
                assert!(board.gpio_note().contains("edge"));
            }
            if board.family == Family::ComputeModule {
                assert!(board.gpio_note().contains("carrier"));
                assert!(!board.gpio_guide().contains("| 1 |"));
            }
        }
    }

    #[test]
    fn pin_functions_name_the_default_buses() {
        assert_eq!(pin_function("j8", G(2)), Some("I2C1 SDA"));
        assert_eq!(pin_function("j8", G(14)), Some("UART TX"));
        assert_eq!(pin_function("j8", G(10)), Some("SPI0 MOSI"));
        assert_eq!(pin_function("j8", G(18)), Some("PWM0"));
        assert_eq!(pin_function("j8", G(17)), None);
        assert_eq!(pin_function("j8", P("5 V")), None);
        assert_eq!(pin_function("p1-rev1", G(0)), Some("I2C0 SDA"));
        assert_eq!(pin_function("pico", G(0)), Some("UART0 TX · I2C0 SDA"));
        assert_eq!(pin_function("pico", G(26)), Some("ADC0 · I2C1 SDA"));
        assert_eq!(pin_function("pico", G(23)), None);
        assert_eq!(pin_function("p5", G(28)), None);
    }

    #[test]
    fn code_numbers_find_their_header_pin() {
        assert_eq!(physical_on_header(17), Some(11));
        assert_eq!(physical_on_header(2), Some(3));
        assert_eq!(physical_on_header(21), Some(40));
        assert_eq!(physical_on_header(0), None);
        assert_eq!(physical_on_header(99), None);
    }

    #[test]
    fn shared_maps_are_the_board_maps() {
        let ids: Vec<_> = all_maps().iter().map(|map| map.id).collect();
        assert_eq!(ids, ["j8", "p1-rev1", "p1-rev2", "p5", "pico"]);
        for board in BOARDS {
            for map in board.pin_maps() {
                let shared = all_maps()
                    .into_iter()
                    .find(|shared| shared.id == map.id)
                    .expect("shared map");
                assert_eq!(shared.rows, map.rows, "{} {}", board.id, map.id);
            }
        }
    }

    #[test]
    fn pin_facts_carry_code_numbers_and_buses() {
        let facts = PinFacts::new(
            "j8",
            Pin {
                physical: 3,
                kind: G(2),
            },
        );
        assert_eq!(facts.gpio, Some(2));
        assert_eq!(facts.function, Some("I2C1 SDA"));
        assert_eq!(facts.kind, "gpio");
        let ground = PinFacts::new(
            "j8",
            Pin {
                physical: 6,
                kind: N,
            },
        );
        assert_eq!(
            (ground.gpio, ground.function, ground.kind),
            (None, None, "ground")
        );
    }
}
