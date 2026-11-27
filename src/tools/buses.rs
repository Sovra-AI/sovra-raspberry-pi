//! I2C scans, the camera check, and loopback tests for the serial port and SPI.

use std::io;
use std::time::Duration;

use serde_json::json;

use super::{Args, Done, Failed, Outcome};
use crate::parse::{self, Camera};
use crate::system::{Cmd, HwError, Probe, System};

/// What usually lives at a common I2C address, in everyday words.
pub fn i2c_guess(address: u16) -> Option<&'static str> {
    Some(match address {
        0x18 | 0x19 => "an LIS3DH motion sensor",
        0x1d | 0x53 => "an ADXL345 motion sensor",
        0x1e => "an HMC5883L compass",
        0x23 => "a BH1750 light sensor",
        0x20..=0x27 => "a pin expander (PCF8574 or MCP23017), often on an LCD screen",
        0x29 => "a VL53L0X distance sensor or TSL2591 light sensor",
        0x38 => "an AHT20 temperature and humidity sensor",
        0x39 => "an APDS9960 gesture sensor or TSL2561 light sensor",
        0x3c | 0x3d => "a small OLED screen (SSD1306 or SH1106)",
        0x3f => "a PCF8574 LCD screen backpack",
        0x40 => "an INA219 power meter, PCA9685 servo driver or HTU21D sensor",
        0x44 | 0x45 => "an SHT3x temperature and humidity sensor",
        0x48..=0x4b => "an ADS1115 analogue converter or TMP102 temperature sensor",
        0x50..=0x57 => "an EEPROM memory chip",
        0x5a => "an MLX90614 infrared thermometer or CCS811 air sensor",
        0x5c => "an AM2320 temperature and humidity sensor",
        0x60 => "an MCP4725 analogue output or Si1145 light sensor",
        0x62 => "an SCD4x carbon dioxide sensor",
        0x68 | 0x69 => "a DS3231 clock or MPU6050 motion sensor",
        0x6a | 0x6b => "an LSM6DS motion sensor",
        0x70 => "an HT16K33 LED driver or TCA9548A multiplexer",
        0x76 | 0x77 => "a BME280 or BMP280 weather sensor",
        _ => return None,
    })
}

pub fn i2c_scan(system: &dyn System, args: &Args<'_>) -> Outcome {
    let bus = u8::try_from(args.number("bus", 1, 30)?).unwrap_or(1);
    let device = format!("/dev/i2c-{bus}");
    if !system.exists(&device) {
        let fix = if bus == 1 {
            " Turn it on with: sudo raspi-config nonint do_i2c 0".to_owned()
        } else {
            String::new()
        };
        return Err(Failed::new(format!(
            "I2C bus {bus} is switched off ({device} is missing).{fix}"
        )));
    }
    let mut found = Vec::new();
    for address in 0x03_u16..=0x77 {
        match system.i2c_probe(bus, address) {
            Ok(Probe::Absent) => {}
            Ok(probe) => found.push(json!({
                "address": format!("0x{address:02x}"),
                "in_use_by_driver": probe == Probe::InUse,
                "maybe": i2c_guess(address),
            })),
            Err(error @ (HwError::Denied(_) | HwError::Unsupported(_))) => return Err(error.into()),
            // One odd address shouldn't stop the scan.
            Err(_) => {}
        }
    }
    let words: Vec<String> = found
        .iter()
        .map(|device| {
            let address = device["address"].as_str().unwrap_or_default();
            match device["maybe"].as_str() {
                Some(maybe) => format!("{address} (probably {maybe})"),
                None => address.to_owned(),
            }
        })
        .collect();
    let summary = match words.len() {
        0 => format!(
            "Nothing answered on I2C bus {bus}. Check the wires: SDA to pin 3, SCL to pin 5, plus 3.3 V and ground."
        ),
        1 => format!("Found 1 device on I2C bus {bus}: {}.", words[0]),
        count => format!(
            "Found {count} devices on I2C bus {bus}: {}.",
            words.join(", ")
        ),
    };
    Ok(Done::new(summary, json!({"bus": bus, "devices": found})))
}

/// The cameras `rpicam-hello` (or the older `libcamera-hello`) can see.
pub fn list_cameras(system: &dyn System) -> Result<Vec<Camera>, Failed> {
    for program in ["rpicam-hello", "libcamera-hello"] {
        let cmd = Cmd::new(program, &["--list-cameras"]).timeout(Duration::from_secs(15));
        match system.run(&cmd) {
            Ok(output) => {
                let text = format!("{}\n{}", output.stdout, output.stderr);
                if output.timed_out {
                    return Err(Failed::new(
                        "The camera check took too long. Another program may be using the camera.",
                    ));
                }
                if text.contains("in use") || text.contains("Device or resource busy") {
                    return Err(Failed::new(
                        "Another program is using the camera. Close it and try again.",
                    ));
                }
                return Ok(parse::cameras(&text));
            }
            Err(error) if error.kind() == io::ErrorKind::NotFound => {}
            Err(error) => return Err(Failed::new(format!("{program} couldn't run: {error}"))),
        }
    }
    Err(Failed::new(
        "The camera programs aren't installed (rpicam-apps).",
    ))
}

/// "imx708 (Camera Module 3, 4608x2592 10-bit RGGB)".
pub fn camera_words(camera: &Camera) -> String {
    let product = match camera.sensor.as_str() {
        "imx708" => Some("Camera Module 3"),
        "imx219" => Some("Camera Module 2"),
        "ov5647" => Some("Camera Module 1"),
        "imx477" => Some("HQ Camera"),
        "imx296" => Some("Global Shutter Camera"),
        "imx500" => Some("AI Camera"),
        _ => None,
    };
    match (product, camera.detail.is_empty()) {
        (Some(product), false) => format!("{} ({product}, {})", camera.sensor, camera.detail),
        (Some(product), true) => format!("{} ({product})", camera.sensor),
        (None, false) => format!("{} ({})", camera.sensor, camera.detail),
        (None, true) => camera.sensor.clone(),
    }
}

pub fn camera(system: &dyn System) -> Outcome {
    let cameras = list_cameras(system).map_err(|failed| {
        if failed.message.contains("aren't installed") {
            Failed::new(format!(
                "{} Install them with: sudo apt install -y rpicam-apps",
                failed.message
            ))
        } else {
            failed
        }
    })?;
    let summary = match cameras.len() {
        0 => "No camera found. If one is plugged in, switch the Pi off and check the ribbon cable: the right way round, pushed fully in, and the latch closed.".to_owned(),
        1 => format!("Found 1 camera: {}.", camera_words(&cameras[0])),
        count => format!(
            "Found {count} cameras: {}.",
            cameras.iter().map(camera_words).collect::<Vec<_>>().join(", ")
        ),
    };
    Ok(Done::new(summary, json!({"cameras": cameras})))
}

fn device_arg(args: &Args<'_>, default: &str, ok: fn(&str) -> bool) -> Result<String, Failed> {
    let device = args.text("device")?.unwrap_or(default);
    if ok(device) {
        Ok(device.to_owned())
    } else {
        Err(Failed::new(format!(
            "\"{device}\" isn't a port I may test."
        )))
    }
}

fn serial_device(device: &str) -> bool {
    device.strip_prefix("/dev/").is_some_and(|name| {
        ["serial", "ttyAMA", "ttyS", "ttyUSB", "ttyACM"]
            .iter()
            .any(|prefix| {
                name.strip_prefix(prefix).is_some_and(|number| {
                    !number.is_empty()
                        && number.len() <= 3
                        && number.bytes().all(|b| b.is_ascii_digit())
                })
            })
    })
}

fn spi_device(device: &str) -> bool {
    device
        .strip_prefix("/dev/spidev")
        .and_then(|rest| rest.split_once('.'))
        .is_some_and(|(bus, cs)| {
            [bus, cs].iter().all(|part| {
                !part.is_empty() && part.len() <= 2 && part.bytes().all(|b| b.is_ascii_digit())
            })
        })
}

pub fn uart_loopback(system: &dyn System, args: &Args<'_>) -> Outcome {
    let device = device_arg(args, "/dev/serial0", serial_device)?;
    if system
        .read("/proc/cmdline")
        .is_ok_and(|cmdline| parse::serial_console(&cmdline))
    {
        return Err(Failed::new(
            "The serial port is being used for a login console, so the test would be garbled. Switch the console off with: sudo raspi-config nonint do_serial_cons 1, then restart.",
        ));
    }
    if !system.exists(&device) {
        return Err(Failed::new(format!(
            "The serial port is switched off ({device} is missing). Turn it on with: sudo raspi-config nonint do_serial_hw 0, then restart."
        )));
    }
    let sent = b"sovra-pi serial loopback 0123456789\n";
    let received = system.uart_exchange(&device, sent)?;
    let data = json!({
        "device": device,
        "sent_bytes": sent.len(),
        "received_bytes": received.len(),
        "matched": received == sent,
    });
    if received == sent {
        Ok(Done::new(
            format!("The serial port works: what went out of TX came back into RX ({device})."),
            data,
        ))
    } else if received.is_empty() {
        Err(Failed::new(
            "Nothing came back. Check that one jumper wire joins TX (pin 8, GPIO 14) to RX (pin 10, GPIO 15), and that nothing else is plugged into those pins.",
        )
        .with(data))
    } else {
        Err(Failed::new(
            "Something came back, but it was garbled. Use a short jumper wire straight from pin 8 to pin 10, with nothing else connected.",
        )
        .with(data))
    }
}

pub fn spi_loopback(system: &dyn System, args: &Args<'_>) -> Outcome {
    let device = device_arg(args, "/dev/spidev0.0", spi_device)?;
    if !system.exists(&device) {
        return Err(Failed::new(format!(
            "SPI is switched off ({device} is missing). Turn it on with: sudo raspi-config nonint do_spi 0"
        )));
    }
    let sent = [
        0x53_u8, 0x6f, 0x76, 0x72, 0x61, 0x55, 0xaa, 0x00, 0xff, 0x12,
    ];
    let received = system.spi_exchange(&device, &sent, 500_000)?;
    let data = json!({"device": device, "matched": received == sent});
    if received == sent {
        Ok(Done::new(
            format!("SPI works: what went out of MOSI came back into MISO ({device})."),
            data,
        ))
    } else if received.iter().all(|&byte| byte == 0) || received.iter().all(|&byte| byte == 0xff) {
        Err(Failed::new(
            "Nothing came back. Check that one jumper wire joins MOSI (pin 19, GPIO 10) to MISO (pin 21, GPIO 9).",
        )
        .with(data))
    } else {
        Err(Failed::new(
            "Something came back, but it was garbled. Use a short jumper wire from pin 19 to pin 21, with nothing else connected.",
        )
        .with(data))
    }
}

#[cfg(test)]
mod tests {
    use serde_json::json;

    use super::*;
    use crate::fake::Fake;
    use crate::system::Output;
    use crate::tools::call;

    #[test]
    fn i2c_scans_name_common_devices_and_explain_a_switched_off_bus() {
        let fake = Fake {
            i2c_present: vec![0x3c, 0x76],
            i2c_in_use: vec![0x1a],
            ..Fake::default()
        }
        .file("/dev/i2c-1", "");
        let done = call(&fake, "i2c_scan", &json!({})).expect("scan");
        assert!(done.summary.contains("Found 3 devices"), "{}", done.summary);
        assert!(done.summary.contains("0x3c (probably a small OLED screen"));
        assert_eq!(done.data["devices"][0]["in_use_by_driver"], true);
        let error = call(&fake, "i2c_scan", &json!({"bus": 3})).expect_err("off");
        assert!(error.message.contains("switched off"));
        let error = call(&Fake::default(), "i2c_scan", &json!({})).expect_err("off");
        assert!(error.message.contains("do_i2c 0"));
        assert_eq!(i2c_guess(0x23), Some("a BH1750 light sensor"));
        assert_eq!(i2c_guess(0x11), None);
    }

    #[test]
    fn cameras_are_listed_with_their_product_names() {
        let fake = Fake::default().command(
            "rpicam-hello --list-cameras",
            Output::ok(include_str!(
                "../../tests/fixtures/pi-5/commands/rpicam-hello.txt"
            )),
        );
        let done = call(&fake, "camera_check", &json!({})).expect("camera");
        assert!(done.summary.contains("Camera Module 3"), "{}", done.summary);
        let none = Fake::default().command(
            "libcamera-hello --list-cameras",
            Output::ok("No cameras available!\n"),
        );
        let done = call(&none, "camera_check", &json!({})).expect("camera");
        assert!(done.summary.contains("ribbon cable"));
        let error = call(&Fake::default(), "camera_check", &json!({})).expect_err("missing");
        assert!(error.message.contains("sudo apt install -y rpicam-apps"));
    }

    #[test]
    fn loopbacks_need_a_jumper_and_say_so() {
        let wired = Fake {
            loopback: true,
            ..Fake::default()
        }
        .file("/dev/serial0", "")
        .file("/dev/spidev0.0", "")
        .file("/proc/cmdline", "console=tty1 root=/dev/mmcblk0p2");
        assert!(call(&wired, "uart_loopback", &json!({})).is_ok());
        assert!(call(&wired, "spi_loopback", &json!({})).is_ok());

        let open = Fake {
            loopback: false,
            ..Fake::default()
        }
        .file("/dev/serial0", "")
        .file("/dev/spidev0.0", "");
        let error = call(&open, "uart_loopback", &json!({})).expect_err("no jumper");
        assert!(error.message.contains("pin 8"));
        let error = call(&open, "spi_loopback", &json!({})).expect_err("no jumper");
        assert!(error.message.contains("pin 19"));

        let console = Fake::default()
            .file("/dev/serial0", "")
            .file("/proc/cmdline", "console=serial0,115200 console=tty1");
        let error = call(&console, "uart_loopback", &json!({})).expect_err("console");
        assert!(error.message.contains("login console"));

        let error = call(&open, "uart_loopback", &json!({"device": "/etc/passwd"}))
            .expect_err("not a port");
        assert!(error.message.contains("isn't a port"));
        assert!(serial_device("/dev/ttyUSB0") && !serial_device("/dev/ttyUSB"));
        assert!(spi_device("/dev/spidev1.2") && !spi_device("/dev/spidev1"));
    }
}
