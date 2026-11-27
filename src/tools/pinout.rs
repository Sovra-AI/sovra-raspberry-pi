//! The `pinout` tool: a board's pin map as facts or as a drawing. Works for any board in
//! the catalogue, so it answers on a Pi or anywhere else.

use std::fmt::Write as _;

use serde_json::json;

use super::{Args, Done, Failed, Outcome};
use crate::boards::{Board, board_from_model, find_board};
use crate::pinout::board_svg;
use crate::pins::PinFacts;
use crate::system::System;

pub fn board_for(system: &dyn System, words: Option<&str>) -> Result<&'static Board, Failed> {
    match words {
        Some(words) => find_board(words).ok_or_else(|| {
            Failed::new(format!(
                "I don't know a board called \"{words}\". Try words such as \"pi 5\", \"pi 4\", \"zero 2\" or \"pico w\"."
            ))
        }),
        None => super::health::model(system)
            .and_then(|model| board_from_model(&model))
            .ok_or_else(|| {
                Failed::new(
                    "Say which board, for example \"pi 5\" or \"pico w\": this computer doesn't report a Raspberry Pi model.",
                )
            }),
    }
}

pub fn pinout(system: &dyn System, args: &Args<'_>) -> Outcome {
    let board = board_for(system, args.text("board")?)?;
    let maps = board.pin_maps();
    if maps.is_empty() {
        return Ok(Done::new(
            format!("{}: {}", board.name, board.gpio_note()),
            json!({"board": board, "maps": [], "source": board.gpio_source()}),
        ));
    }
    let available: Vec<&str> = maps.iter().map(|map| map.id).collect();
    let maps = match args.text("map")? {
        None => maps,
        Some(wanted) => {
            let chosen: Vec<_> = maps.into_iter().filter(|map| map.id == wanted).collect();
            if chosen.is_empty() {
                return Err(Failed::new(format!(
                    "The {} has no {wanted} connector. It has: {}.",
                    board.name,
                    available.join(", ")
                )));
            }
            chosen
        }
    };
    if args.flag("svg")? {
        let map = &maps[0];
        let others: Vec<&str> = available
            .iter()
            .copied()
            .filter(|id| *id != map.id)
            .collect();
        let mut summary = format!(
            "A drawing of the {} pins ({}). Save it as a picture to open or print it.",
            board.name, map.title
        );
        if !others.is_empty() {
            let _ = write!(
                summary,
                " It also has: {} (ask with map).",
                others.join(", ")
            );
        }
        return Ok(Done::new(
            summary,
            json!({
                "board": board.id,
                "map": map.id,
                "other_maps": others,
                "svg": board_svg(board, map),
            }),
        ));
    }
    let maps_json: Vec<_> = maps
        .iter()
        .map(|map| {
            json!({
                "id": map.id,
                "title": map.title,
                "orientation": map.orientation,
                "pins": map.pins().map(|pin| PinFacts::new(map.id, pin)).collect::<Vec<_>>(),
            })
        })
        .collect();
    Ok(Done::new(
        format!(
            "The {} pin map. Physical pin numbers are positions on the board; GPIO numbers are what code uses (physical pin 11 is GPIO 17 on the 40-pin header). Use 3.3 V signals only.",
            board.name
        ),
        json!({
            "board": board,
            "note": board.gpio_note(),
            "source": board.gpio_source(),
            "maps": maps_json,
        }),
    ))
}

#[cfg(test)]
mod tests {
    use serde_json::json;

    use crate::fake::Fake;
    use crate::tools::{call, envelope};

    #[test]
    fn everyday_words_and_this_pi_find_the_board() {
        let fake = Fake::default();
        let done = call(&fake, "pinout", &json!({"board": "pi 4"})).expect("pinout");
        assert_eq!(done.data["board"]["id"], "pi-4-b");
        assert_eq!(done.data["maps"][0]["pins"][10]["gpio"], 17);
        let done = call(&fake, "pinout", &json!({"board": "zero 2"})).expect("pinout");
        assert_eq!(done.data["board"]["id"], "zero-2-w");
        let done = call(&fake, "pinout", &json!({"board": "pico w"})).expect("pinout");
        assert_eq!(done.data["board"]["id"], "pico-w");

        let pi = Fake::default().file(
            "/proc/device-tree/model",
            "Raspberry Pi 5 Model B Rev 1.0\0",
        );
        let done = call(&pi, "pinout", &json!({})).expect("this pi");
        assert_eq!(done.data["board"]["id"], "pi-5");
        assert!(call(&fake, "pinout", &json!({})).is_err());
        let error = call(&fake, "pinout", &json!({"board": "arduino"})).expect_err("unknown");
        assert!(error.message.contains("pico w"));
    }

    #[test]
    fn drawings_fit_in_a_result_and_extra_connectors_are_named() {
        let fake = Fake::default();
        for board in crate::boards::BOARDS {
            let outcome = call(&fake, "pinout", &json!({"board": board.id, "svg": true}));
            let value = envelope("pinout", &outcome);
            assert!(value.get("truncated").is_none(), "{}", board.id);
            assert!(value.to_string().len() <= crate::bound::MAX_RESULT_BYTES);
        }
        let done = call(&fake, "pinout", &json!({"board": "pi-1-b", "svg": true})).expect("svg");
        assert!(done.data["svg"].as_str().expect("svg").starts_with("<svg"));
        assert_eq!(done.data["other_maps"], json!(["p1-rev2", "p5"]));
        let done = call(&fake, "pinout", &json!({"board": "pi-1-b", "map": "p5"})).expect("p5");
        assert_eq!(done.data["maps"].as_array().expect("maps").len(), 1);
        assert!(call(&fake, "pinout", &json!({"board": "pi 5", "map": "pico"})).is_err());
        let done = call(&fake, "pinout", &json!({"board": "compute module 4"})).expect("cm");
        assert!(done.summary.contains("carrier"));
    }
}
