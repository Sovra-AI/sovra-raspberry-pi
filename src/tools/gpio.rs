//! GPIO: list the lines, read one, and drive one briefly before releasing it.

use std::time::Duration;

use std::fmt::Write as _;

use serde_json::json;

use super::{Args, Done, Failed, Outcome};
use crate::pins::physical_on_header;
use crate::system::{LineRef, System};

/// The longest a pin may be driven in one call.
pub const MAX_DRIVE_MS: u64 = 10_000;

fn line(args: &Args<'_>) -> Result<LineRef, Failed> {
    let gpio = u32::try_from(args.required_number("gpio", 63)?).unwrap_or(u32::MAX);
    let chip = match args.text("chip")? {
        None => None,
        Some(chip) if valid_chip(chip) => Some(chip.to_owned()),
        Some(chip) => {
            return Err(Failed::new(format!(
                "\"{chip}\" isn't a GPIO chip. Use a name such as gpiochip0, or leave it out."
            )));
        }
    };
    Ok(LineRef { gpio, chip })
}

/// `gpiochip4` or `/dev/gpiochip4`, nothing else.
fn valid_chip(chip: &str) -> bool {
    chip.strip_prefix("/dev/")
        .unwrap_or(chip)
        .strip_prefix("gpiochip")
        .is_some_and(|number| {
            !number.is_empty() && number.len() <= 3 && number.bytes().all(|b| b.is_ascii_digit())
        })
}

fn pin_words(gpio: u32) -> String {
    physical_on_header(gpio).map_or_else(
        || format!("GPIO {gpio}"),
        |physical| format!("GPIO {gpio} (physical pin {physical})"),
    )
}

pub fn info(system: &dyn System) -> Outcome {
    let chips = system.gpio_chips()?;
    let lines: usize = chips.iter().map(|chip| chip.lines.len()).sum();
    let used: Vec<String> = chips
        .iter()
        .flat_map(|chip| chip.lines.iter())
        .filter(|line| line.used)
        .map(|line| {
            let name = if line.name.is_empty() {
                format!("line {}", line.offset)
            } else {
                line.name.clone()
            };
            if line.consumer.is_empty() {
                name
            } else {
                format!("{name} ({})", line.consumer)
            }
        })
        .collect();
    let header = chips
        .iter()
        .find(|chip| chip.lines.iter().any(|line| line.name == "GPIO17"))
        .or_else(|| chips.iter().find(|chip| chip.label.starts_with("pinctrl-")));
    let mut summary = format!(
        "{} GPIO chip{} with {lines} lines.",
        chips.len(),
        if chips.len() == 1 { "" } else { "s" }
    );
    if let Some(header) = header {
        let _ = write!(
            summary,
            " The header pins are on {} ({}).",
            header.path, header.label
        );
    }
    match used.len() {
        0 => summary.push_str(" Nothing is using a line."),
        count => {
            let _ = write!(
                summary,
                " {count} in use: {}.",
                used.iter().take(8).cloned().collect::<Vec<_>>().join(", ")
            );
        }
    }
    Ok(Done::new(
        summary,
        json!({"header_chip": header.map(|chip| &chip.path), "chips": chips}),
    ))
}

pub fn read(system: &dyn System, args: &Args<'_>) -> Outcome {
    let line = line(args)?;
    let high = system.gpio_read(&line)?;
    Ok(Done::new(
        format!(
            "{} is {}.",
            pin_words(line.gpio),
            if high { "high (3.3 V)" } else { "low (0 V)" }
        ),
        json!({"gpio": line.gpio, "physical_pin": physical_on_header(line.gpio), "high": high}),
    ))
}

/// Why a pin should be left alone right now, if it should.
fn reserved(system: &dyn System, gpio: u32) -> Option<String> {
    match gpio {
        0 | 1 => Some(
            "GPIO 0 and 1 (pins 27 and 28) identify add-on boards; driving them can confuse an attached HAT."
                .to_owned(),
        ),
        2 | 3 if system.exists("/dev/i2c-1") => Some(format!(
            "GPIO {gpio} carries I2C, which is switched on; driving it can upset connected sensors."
        )),
        7..=11 if system.exists("/dev/spidev0.0") => Some(format!(
            "GPIO {gpio} carries SPI, which is switched on."
        )),
        14 | 15 if system.exists("/dev/serial0") => Some(format!(
            "GPIO {gpio} carries the serial port, which is switched on."
        )),
        _ => None,
    }
}

pub fn write(system: &dyn System, args: &Args<'_>) -> Outcome {
    let line = line(args)?;
    let high = args
        .required_flag("value")
        .map_err(|_| Failed::new("value is needed: true for high (3.3 V) or false for low."))?;
    let millis = args.number("duration_ms", 1000, MAX_DRIVE_MS)?.max(1);
    if !args.flag("force")?
        && let Some(reason) = reserved(system, line.gpio)
    {
        return Err(Failed::new(format!(
            "I left {} alone. {reason} Pick another pin, or set force if you're sure.",
            pin_words(line.gpio)
        )));
    }
    system.gpio_write(&line, high, Duration::from_millis(millis))?;
    Ok(Done::new(
        format!(
            "{} was {} for {:.1} s and is released again (an input), so nothing stays switched on.",
            pin_words(line.gpio),
            if high { "high (3.3 V)" } else { "low (0 V)" },
            millis as f64 / 1000.0
        ),
        json!({
            "gpio": line.gpio,
            "physical_pin": physical_on_header(line.gpio),
            "high": high,
            "duration_ms": millis,
            "released": true,
        }),
    ))
}

#[cfg(test)]
mod tests {
    use serde_json::json;

    use crate::fake::Fake;
    use crate::system::{Chip, Line};
    use crate::tools::call;

    fn chip() -> Chip {
        Chip {
            path: "/dev/gpiochip0".into(),
            name: "gpiochip0".into(),
            label: "pinctrl-rp1".into(),
            lines: vec![
                Line {
                    offset: 17,
                    name: "GPIO17".into(),
                    used: false,
                    consumer: String::new(),
                    output: false,
                },
                Line {
                    offset: 4,
                    name: "GPIO4".into(),
                    used: true,
                    consumer: "onewire@0".into(),
                    output: false,
                },
            ],
        }
    }

    #[test]
    fn info_finds_the_header_chip_and_busy_lines() {
        let fake = Fake {
            chips: vec![chip()],
            ..Fake::default()
        };
        let done = call(&fake, "gpio_info", &json!({})).expect("info");
        assert!(done.summary.contains("/dev/gpiochip0"), "{}", done.summary);
        assert!(done.summary.contains("GPIO4 (onewire@0)"));
        let error = call(&Fake::default(), "gpio_info", &json!({})).expect_err("no chips");
        assert!(error.message.contains("No GPIO chips"));
    }

    #[test]
    fn reads_name_the_physical_pin() {
        let fake = Fake {
            high: vec![17],
            ..Fake::default()
        };
        let done = call(&fake, "gpio_read", &json!({"gpio": 17})).expect("read");
        assert_eq!(done.summary, "GPIO 17 (physical pin 11) is high (3.3 V).");
        let done = call(&fake, "gpio_read", &json!({"gpio": 22})).expect("read");
        assert!(done.summary.contains("low"));
        assert!(call(&fake, "gpio_read", &json!({})).is_err());
        assert!(call(&fake, "gpio_read", &json!({"gpio": 64})).is_err());
        let error =
            call(&fake, "gpio_read", &json!({"gpio": 4, "chip": "../x"})).expect_err("bad chip");
        assert!(error.message.contains("isn't a GPIO chip"));
    }

    #[test]
    fn writes_are_capped_released_and_keep_off_enabled_buses() {
        let fake = Fake::default().file("/dev/i2c-1", "");
        let done = call(
            &fake,
            "gpio_write",
            &json!({"gpio": 17, "value": true, "duration_ms": 250}),
        )
        .expect("write");
        assert!(done.summary.contains("released"));
        assert_eq!(fake.ran(), ["write GPIO 17 high for 250 ms then input"]);

        let error = call(
            &fake,
            "gpio_write",
            &json!({"gpio": 17, "value": true, "duration_ms": 60_000}),
        )
        .expect_err("too long");
        assert!(error.message.contains("10000"));

        let error = call(&fake, "gpio_write", &json!({"gpio": 2, "value": true})).expect_err("i2c");
        assert!(error.message.contains("I2C"));
        call(
            &fake,
            "gpio_write",
            &json!({"gpio": 2, "value": false, "force": true}),
        )
        .expect("forced");
        assert!(call(&fake, "gpio_write", &json!({"gpio": 0, "value": true})).is_err());
        // SPI is off on this fake, so its pins are free.
        call(&fake, "gpio_write", &json!({"gpio": 10, "value": true})).expect("spi off");
        let error = call(&fake, "gpio_write", &json!({"gpio": 17})).expect_err("no value");
        assert!(error.message.contains("value is needed"));
    }
}
