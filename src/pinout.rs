//! The drawn pinout: an SVG built from the pin data, never an imported image. It is
//! self-contained (no fonts, scripts or links) so it opens anywhere, light or dark.

use std::fmt::Write as _;

use crate::pins::{Pin, PinKind, PinMap, pin_function};

const WIDTH: u32 = 760;
const ROW: u32 = 30;
const HEADER_TOP: u32 = 96;
const HALF_GAP: u32 = 18;
const DOT: u32 = 11;
const LABEL_GAP: u32 = 12;
const NOTE_LINE: u32 = 17;
/// Characters per wrapped note line at the note font size.
const NOTE_WIDTH: usize = 104;

/// Colours as CSS classes, with a dark variant for viewers that prefer it.
const STYLE: &str = "text{font-family:system-ui,-apple-system,'Segoe UI',sans-serif;fill:#1f2330}.bg{fill:#ffffff}.m{fill:#575c6e}.n{font-size:10px;font-weight:700;fill:#ffffff;text-anchor:middle}.o{fill:none;stroke:#8a8fa3}.gpio{fill:#2459c9}.power{fill:#c8261e}.ground{fill:#3d4150}.other{fill:#a35f00}@media (prefers-color-scheme:dark){text{fill:#eceef4}.bg{fill:#16181f}.m{fill:#b3b8c8}.n{fill:#ffffff}.o{stroke:#666b7e}.gpio{fill:#4f7fe8}.power{fill:#e0483f}.ground{fill:#6a6f82}.other{fill:#c47d14}}";

/// What a drawing says about itself besides the pins.
pub struct Caption<'a> {
    /// The board's name, or "Raspberry Pi 40-pin header" for a shared drawing.
    pub title: &'a str,
    /// Lines of plain notes under the pins: orientation, revision caveats, who uses it.
    pub notes: &'a [&'a str],
}

/// Draws one connector.
pub fn svg(map: &PinMap, caption: &Caption<'_>) -> String {
    let rows = u32::try_from(map.rows.len()).unwrap_or(0);
    let mut notes: Vec<String> = Vec::new();
    for note in caption.notes.iter().copied().chain([
        "Use 3.3 V signals only: never connect 5 V or a motor straight to a GPIO pin. Switch off before changing wires.",
    ]) {
        notes.extend(wrap(note, NOTE_WIDTH));
    }
    let pins_bottom = HEADER_TOP + rows * ROW;
    let legend_y = pins_bottom + 34;
    let notes_top = legend_y + 30;
    let notes_count = u32::try_from(notes.len()).unwrap_or(0);
    let height = notes_top + notes_count * NOTE_LINE + 12;
    let centre = WIDTH / 2;
    let title = escape(caption.title);
    let subtitle = escape(map.title);
    let mut out = String::with_capacity(12 * 1024);
    let _ = write!(
        out,
        r#"<svg xmlns="http://www.w3.org/2000/svg" width="{WIDTH}" height="{height}" viewBox="0 0 {WIDTH} {height}" role="img" aria-label="{title} pinout · {subtitle}"><title>{title} pinout · {subtitle}</title><style>{STYLE}</style><rect class="bg" width="{WIDTH}" height="{height}"/><text x="24" y="36" font-size="20" font-weight="700">{title}</text><text class="m" x="24" y="60" font-size="13">{subtitle}</text>"#,
    );
    if map.id == "pico" {
        let _ = write!(
            out,
            r#"<rect class="o" x="{x}" y="{y}" width="44" height="20" rx="4"/><text class="m" x="{centre}" y="{ty}" font-size="11" text-anchor="middle">USB</text>"#,
            x = centre - 22,
            y = HEADER_TOP - 30,
            ty = HEADER_TOP - 16,
        );
    }
    let _ = write!(
        out,
        r#"<rect class="o" x="{x}" y="{y}" width="{w}" height="{h}" rx="8"/>"#,
        x = centre - HALF_GAP - DOT - 7,
        y = HEADER_TOP - 7,
        w = (HALF_GAP + DOT + 7) * 2,
        h = rows.saturating_sub(1) * ROW + 2 * DOT + 14,
    );
    for (row, [left, right]) in (0_u32..).zip(&map.rows) {
        let y = HEADER_TOP + row * ROW + DOT;
        draw_pin(&mut out, map.id, *left, centre - HALF_GAP, y, Side::Left);
        draw_pin(&mut out, map.id, *right, centre + HALF_GAP, y, Side::Right);
    }
    for (index, (name, class)) in (0_u32..).zip([
        ("GPIO (code number)", "gpio"),
        ("Power", "power"),
        ("Ground", "ground"),
        ("Reserved or control", "other"),
    ]) {
        let x = 24 + index * 170;
        let _ = write!(
            out,
            r#"<circle class="{class}" cx="{x}" cy="{legend_y}" r="7"/><text x="{tx}" y="{ty}" font-size="13">{name}</text>"#,
            tx = x + 13,
            ty = legend_y + 5,
        );
    }
    for (index, line) in (0_u32..).zip(&notes) {
        let _ = write!(
            out,
            r#"<text class="m" x="24" y="{y}" font-size="12">{line}</text>"#,
            y = notes_top + index * NOTE_LINE,
            line = escape(line),
        );
    }
    out.push_str("</svg>");
    out
}

#[derive(Clone, Copy)]
enum Side {
    Left,
    Right,
}

fn draw_pin(out: &mut String, map_id: &str, pin: Pin, x: u32, y: u32, side: Side) {
    let class = pin.kind.class();
    // Pin 1 is square, as it is on the board itself.
    if pin.physical == 1 {
        let _ = write!(
            out,
            r#"<rect class="{class}" x="{rx}" y="{ry}" width="{s}" height="{s}" rx="3"/>"#,
            rx = x - DOT,
            ry = y - DOT,
            s = DOT * 2,
        );
    } else {
        let _ = write!(
            out,
            r#"<circle class="{class}" cx="{x}" cy="{y}" r="{DOT}"/>"#
        );
    }
    let _ = write!(
        out,
        r#"<text class="n" x="{x}" y="{ny}">{number}</text>"#,
        ny = y + 4,
        number = pin.physical,
    );
    let (label_x, anchor) = match side {
        Side::Left => (x - DOT - LABEL_GAP, "end"),
        Side::Right => (x + DOT + LABEL_GAP, "start"),
    };
    let label = escape(&pin.label());
    let function = pin_function(map_id, pin.kind)
        .map(|function| format!(r#"<tspan class="m"> · {}</tspan>"#, escape(function)))
        .unwrap_or_default();
    let weight = if matches!(pin.kind, PinKind::Gpio(_)) {
        r#" font-weight="600""#
    } else {
        ""
    };
    let _ = write!(
        out,
        r#"<text x="{label_x}" y="{ty}" font-size="13" text-anchor="{anchor}"{weight}>{label}{function}</text>"#,
        ty = y + 5,
    );
}

/// Breaks prose into lines of at most `width` characters at spaces.
fn wrap(text: &str, width: usize) -> Vec<String> {
    let mut lines = Vec::new();
    let mut line = String::new();
    for word in text.split_whitespace() {
        if !line.is_empty() && line.chars().count() + 1 + word.chars().count() > width {
            lines.push(std::mem::take(&mut line));
        }
        if !line.is_empty() {
            line.push(' ');
        }
        line.push_str(word);
    }
    if !line.is_empty() {
        lines.push(line);
    }
    lines
}

pub fn escape(text: &str) -> String {
    let mut out = String::with_capacity(text.len());
    for ch in text.chars() {
        match ch {
            '&' => out.push_str("&amp;"),
            '<' => out.push_str("&lt;"),
            '>' => out.push_str("&gt;"),
            '"' => out.push_str("&quot;"),
            '\'' => out.push_str("&apos;"),
            _ => out.push(ch),
        }
    }
    out
}

/// The drawing of one board's connector, titled with the board's name.
pub fn board_svg(board: &crate::boards::Board, map: &PinMap) -> String {
    svg(
        map,
        &Caption {
            title: board.name,
            notes: &[map.orientation, board.gpio_note()],
        },
    )
}

/// The shared drawing of a connector, for the files that ship with the skill.
pub fn shared_svg(map: &PinMap) -> String {
    let title = match map.id {
        "j8" => "Raspberry Pi 40-pin GPIO header",
        "p1-rev1" | "p1-rev2" => "Original Raspberry Pi 26-pin header",
        "p5" => "Original Raspberry Pi P5 pads",
        "pico" => "Raspberry Pi Pico pins",
        _ => map.title,
    };
    let used_by = format!("For: {}", crate::pins::used_by(map.id));
    svg(
        map,
        &Caption {
            title,
            notes: &[&used_by, map.orientation],
        },
    )
}

/// Where the pre-drawn pictures live, next to the skill that saves them.
pub const SKILL_PINOUTS: &str = "skills/show-pi-pins/pinouts";

/// Every pre-drawn picture as (file name, SVG): one per board connector, named by board
/// id (`pi-5.svg`, `pi-1-b-p5.svg`), plus each connector on its own (`connector-j8.svg`).
pub fn skill_files() -> Vec<(String, String)> {
    let mut files = Vec::new();
    for board in crate::boards::BOARDS {
        let maps = board.pin_maps();
        let several = maps.len() > 1;
        for map in &maps {
            let name = if several {
                format!("{}-{}.svg", board.id, map.id)
            } else {
                format!("{}.svg", board.id)
            };
            files.push((name, board_svg(board, map)));
        }
    }
    for map in crate::pins::all_maps() {
        files.push((format!("connector-{}.svg", map.id), shared_svg(&map)));
    }
    files.sort();
    files
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::boards::{BOARDS, board};
    use crate::pins::all_maps;

    #[test]
    fn every_board_and_connector_draws_every_pin() {
        for board in BOARDS {
            for map in board.pin_maps() {
                let svg = board_svg(board, &map);
                assert!(svg.starts_with("<svg "), "{}", board.id);
                assert!(svg.ends_with("</svg>"));
                assert_eq!(svg.matches("<text").count(), svg.matches("</text>").count());
                for pin in map.pins() {
                    assert!(
                        svg.contains(&format!(">{}</text>", pin.physical)),
                        "{} pin {}",
                        board.id,
                        pin.physical
                    );
                }
                // Leaves room in a 16 KiB tool result.
                assert!(svg.len() < 14 * 1024, "{} is {} bytes", board.id, svg.len());
            }
        }
    }

    #[test]
    fn labels_show_the_bus_beside_the_gpio() {
        let pi = board("pi-5").expect("board");
        let svg = board_svg(pi, &pi.pin_maps()[0]);
        assert!(svg.contains("GPIO 2<tspan"));
        assert!(svg.contains("I2C1 SDA"));
        assert!(svg.contains("Raspberry Pi 5"));
        assert!(svg.contains("never connect 5 V"));
    }

    #[test]
    fn text_is_escaped() {
        let map = &all_maps()[0];
        let svg = svg(
            map,
            &Caption {
                title: "A & <B>",
                notes: &["\"quoted\""],
            },
        );
        assert!(svg.contains("A &amp; &lt;B&gt;"));
        assert!(!svg.contains("<B>"));
        assert!(svg.contains("&quot;quoted&quot;"));
    }

    #[test]
    fn drawings_are_self_contained_and_deterministic() {
        for map in all_maps() {
            let svg = shared_svg(&map);
            assert_eq!(svg, shared_svg(&map));
            for banned in [
                "<script",
                "href",
                "url(",
                "@import",
                "<image",
                "<foreignObject",
            ] {
                assert!(!svg.contains(banned), "{} has {banned}", map.id);
            }
        }
    }

    #[test]
    fn notes_wrap_at_word_boundaries() {
        let lines = wrap("one two three four five", 9);
        assert_eq!(lines, ["one two", "three", "four five"]);
        assert_eq!(wrap("", 10), Vec::<String>::new());
    }
}
