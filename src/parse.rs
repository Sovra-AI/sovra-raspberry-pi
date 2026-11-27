//! Pure parsers for what the Pi reports: `/proc` files, `vcgencmd`, `ip`, `systemctl`
//! and the camera apps. Each takes text and returns plain data, so each is unit-tested.

use serde::Serialize;

/// `/proc/device-tree/model` ends with a NUL byte.
pub fn model(text: &str) -> Option<String> {
    let model = text.trim_end_matches('\0').trim();
    (!model.is_empty()).then(|| model.chars().take(120).collect())
}

/// Seconds since boot, from `/proc/uptime`.
pub fn uptime(text: &str) -> Option<f64> {
    text.split_whitespace()
        .next()?
        .parse::<f64>()
        .ok()
        .filter(|seconds| seconds.is_finite() && *seconds >= 0.0)
}

/// Degrees Celsius from a thermal zone's millidegree `temp` file.
pub fn temperature(text: &str) -> Option<f64> {
    let milli: i64 = text.trim().parse().ok()?;
    let celsius = milli as f64 / 1000.0;
    (-60.0..=150.0).contains(&celsius).then_some(celsius)
}

/// `temp=52.1'C` from `vcgencmd measure_temp`, for Pis without a thermal zone file.
pub fn measure_temp(text: &str) -> Option<f64> {
    let value = text.trim().strip_prefix("temp=")?;
    let celsius: f64 = value.trim_end_matches("'C").parse().ok()?;
    (-60.0..=150.0).contains(&celsius).then_some(celsius)
}

/// The number of processors in `/proc/cpuinfo`.
pub fn cpu_count(text: &str) -> usize {
    text.lines()
        .filter(|line| {
            line.split(':')
                .next()
                .is_some_and(|key| key.trim() == "processor")
        })
        .count()
}

#[derive(Debug, Clone, Copy, PartialEq, Serialize)]
pub struct Load {
    pub one: f64,
    pub five: f64,
    pub fifteen: f64,
}

pub fn load(text: &str) -> Option<Load> {
    let mut parts = text.split_whitespace().map(str::parse::<f64>);
    Some(Load {
        one: parts.next()?.ok()?,
        five: parts.next()?.ok()?,
        fifteen: parts.next()?.ok()?,
    })
}

#[derive(Debug, Clone, Copy, PartialEq, Eq, Serialize)]
pub struct Memory {
    pub total_kib: u64,
    pub available_kib: u64,
    pub swap_total_kib: u64,
    pub swap_free_kib: u64,
}

pub fn meminfo(text: &str) -> Option<Memory> {
    let field = |name: &str| {
        text.lines().find_map(|line| {
            let rest = line.strip_prefix(name)?.strip_prefix(':')?;
            rest.split_whitespace().next()?.parse::<u64>().ok()
        })
    };
    let total = field("MemTotal")?;
    // Kernels before 3.14 lack MemAvailable; free plus page cache is the old estimate.
    let available =
        field("MemAvailable").or_else(|| Some(field("MemFree")? + field("Cached").unwrap_or(0)))?;
    Some(Memory {
        total_kib: total,
        available_kib: available.min(total),
        swap_total_kib: field("SwapTotal").unwrap_or(0),
        swap_free_kib: field("SwapFree").unwrap_or(0),
    })
}

/// The flags `vcgencmd get_throttled` reports, decoded.
#[derive(Debug, Clone, Copy, PartialEq, Eq, Serialize, Default)]
#[expect(
    clippy::struct_excessive_bools,
    reason = "these are the firmware's own eight independent flags"
)]
pub struct Throttled {
    pub raw: u32,
    pub under_voltage_now: bool,
    pub frequency_capped_now: bool,
    pub throttled_now: bool,
    pub soft_temperature_limit_now: bool,
    pub under_voltage_since_boot: bool,
    pub frequency_capped_since_boot: bool,
    pub throttled_since_boot: bool,
    pub soft_temperature_limit_since_boot: bool,
}

impl Throttled {
    pub const fn from_bits(raw: u32) -> Self {
        const fn bit_of(raw: u32, n: u32) -> bool {
            raw & (1 << n) != 0
        }
        Self {
            raw,
            under_voltage_now: bit_of(raw, 0),
            frequency_capped_now: bit_of(raw, 1),
            throttled_now: bit_of(raw, 2),
            soft_temperature_limit_now: bit_of(raw, 3),
            under_voltage_since_boot: bit_of(raw, 16),
            frequency_capped_since_boot: bit_of(raw, 17),
            throttled_since_boot: bit_of(raw, 18),
            soft_temperature_limit_since_boot: bit_of(raw, 19),
        }
    }

    pub const fn any_now(self) -> bool {
        self.raw & 0xF != 0
    }

    pub const fn any_since_boot(self) -> bool {
        self.raw & 0xF_0000 != 0
    }

    /// One plain sentence about power and heat.
    pub fn words(self) -> &'static str {
        if self.under_voltage_now {
            "The power supply is too weak right now. Use the official power supply and a short, thick cable."
        } else if self.throttled_now || self.frequency_capped_now || self.soft_temperature_limit_now
        {
            "The Pi is slowing itself down right now to stay cool. Give it air or a heatsink or fan."
        } else if self.under_voltage_since_boot {
            "Power dipped too low at some point since it started. A better power supply would help."
        } else if self.any_since_boot() {
            "It slowed itself down for heat at some point since it started, but is fine now."
        } else {
            "Power and temperature have been fine since it started."
        }
    }
}

/// `throttled=0x50005` from `vcgencmd get_throttled`.
pub fn throttled(text: &str) -> Option<Throttled> {
    let value = text.trim().strip_prefix("throttled=")?;
    let raw = match value.strip_prefix("0x") {
        Some(hex) => u32::from_str_radix(hex, 16).ok()?,
        None => value.parse().ok()?,
    };
    Some(Throttled::from_bits(raw))
}

#[derive(Debug, Clone, PartialEq, Eq, Serialize)]
pub struct Interface {
    pub name: String,
    pub ipv4: Vec<String>,
}

/// `ip -o -4 addr show`, one address per line:
/// `2: wlan0    inet 192.168.1.20/24 brd 192.168.1.255 scope global dynamic wlan0`.
pub fn ip_addresses(text: &str) -> Vec<Interface> {
    let mut interfaces: Vec<Interface> = Vec::new();
    for line in text.lines() {
        let mut parts = line.split_whitespace();
        let (Some(_index), Some(name), Some("inet"), Some(address)) =
            (parts.next(), parts.next(), parts.next(), parts.next())
        else {
            continue;
        };
        let name = name.trim_end_matches(':').to_owned();
        if name == "lo" {
            continue;
        }
        let address = address.split('/').next().unwrap_or(address).to_owned();
        match interfaces
            .iter_mut()
            .find(|interface| interface.name == name)
        {
            Some(interface) => interface.ipv4.push(address),
            None => interfaces.push(Interface {
                name,
                ipv4: vec![address],
            }),
        }
    }
    interfaces
}

#[derive(Debug, Clone, PartialEq, Eq, Serialize)]
pub struct Unit {
    pub unit: String,
    pub active: String,
    pub sub: String,
    pub description: String,
}

/// `systemctl list-units --no-legend --plain`: `UNIT LOAD ACTIVE SUB DESCRIPTION…`.
pub fn units(text: &str) -> Vec<Unit> {
    text.lines()
        .filter_map(|line| {
            let line = line.trim_start_matches(['●', '*', ' ']);
            let mut parts = line.split_whitespace();
            let unit = parts.next()?.to_owned();
            let _load = parts.next()?;
            let active = parts.next()?.to_owned();
            let sub = parts.next()?.to_owned();
            let description = parts.collect::<Vec<_>>().join(" ");
            Some(Unit {
                unit,
                active,
                sub,
                description,
            })
        })
        .collect()
}

#[derive(Debug, Clone, PartialEq, Eq, Serialize)]
pub struct Camera {
    pub index: u32,
    pub sensor: String,
    pub detail: String,
}

/// `rpicam-hello --list-cameras`:
/// `0 : imx708 [4608x2592 10-bit RGGB] (/base/axi/pcie@120000/rp1/i2c@88000/imx708@1a)`.
pub fn cameras(text: &str) -> Vec<Camera> {
    text.lines()
        .filter_map(|line| {
            let (index, rest) = line.trim().split_once(" : ")?;
            let index = index.trim().parse().ok()?;
            let (sensor, detail) = rest.split_once(' ').unwrap_or((rest, ""));
            let detail = detail
                .trim()
                .strip_prefix('[')
                .and_then(|detail| detail.split_once(']'))
                .map_or(detail.trim(), |(inside, _)| inside);
            Some(Camera {
                index,
                sensor: sensor.trim().to_owned(),
                detail: detail.to_owned(),
            })
        })
        .collect()
}

/// `PRETTY_NAME` from `/etc/os-release`.
pub fn os_name(text: &str) -> Option<String> {
    text.lines().find_map(|line| {
        let value = line.strip_prefix("PRETTY_NAME=")?;
        Some(value.trim().trim_matches('"').to_owned())
    })
}

/// Whether the kernel command line sends its console (and a login) to the serial port.
pub fn serial_console(cmdline: &str) -> bool {
    cmdline.split_whitespace().any(|part| {
        part.strip_prefix("console=").is_some_and(|device| {
            ["serial", "ttyAMA", "ttyS"]
                .iter()
                .any(|prefix| device.starts_with(prefix))
        })
    })
}

/// "3 days 4 hours", "2 hours 5 minutes", "40 seconds".
pub fn duration_words(seconds: f64) -> String {
    #[expect(
        clippy::cast_possible_truncation,
        clippy::cast_sign_loss,
        reason = "uptime is non-negative and far below u64::MAX seconds"
    )]
    let total = seconds.max(0.0) as u64;
    let plural =
        |count: u64, unit: &str| format!("{count} {unit}{}", if count == 1 { "" } else { "s" });
    let (days, hours, minutes) = (total / 86_400, total % 86_400 / 3600, total % 3600 / 60);
    if days > 0 {
        format!("{} {}", plural(days, "day"), plural(hours, "hour"))
    } else if hours > 0 {
        format!("{} {}", plural(hours, "hour"), plural(minutes, "minute"))
    } else if minutes > 0 {
        plural(minutes, "minute")
    } else {
        plural(total, "second")
    }
}

/// "6.1 GB", "512 MB".
pub fn bytes_words(bytes: u64) -> String {
    const GB: f64 = 1_000_000_000.0;
    let bytes = bytes as f64;
    if bytes >= GB {
        format!("{:.1} GB", bytes / GB)
    } else {
        format!("{:.0} MB", bytes / 1_000_000.0)
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn proc_files_parse() {
        assert_eq!(
            model("Raspberry Pi 5 Model B Rev 1.0\0").as_deref(),
            Some("Raspberry Pi 5 Model B Rev 1.0")
        );
        assert_eq!(model("\0"), None);
        assert_eq!(uptime("273912.47 1043219.11\n"), Some(273_912.47));
        assert_eq!(uptime("nonsense"), None);
        assert_eq!(temperature("52150\n"), Some(52.15));
        assert_eq!(temperature("999999"), None);
        assert_eq!(temperature(""), None);
        assert_eq!(
            load("0.52 0.58 0.59 1/389 12345\n"),
            Some(Load {
                one: 0.52,
                five: 0.58,
                fifteen: 0.59
            })
        );
        assert_eq!(load("0.5"), None);
        assert_eq!(measure_temp("temp=48.3'C\n"), Some(48.3));
        assert_eq!(measure_temp("error"), None);
        assert_eq!(
            cpu_count("processor\t: 0\nBogoMIPS: 108\n\nprocessor\t: 1\nmodel name: x\n"),
            2
        );
    }

    #[test]
    fn meminfo_prefers_mem_available_and_falls_back() {
        let modern = "MemTotal:        8245760 kB\nMemFree:         4000000 kB\nMemAvailable:    6123456 kB\nCached:  100 kB\nSwapTotal:        204796 kB\nSwapFree:         204796 kB\n";
        assert_eq!(
            meminfo(modern),
            Some(Memory {
                total_kib: 8_245_760,
                available_kib: 6_123_456,
                swap_total_kib: 204_796,
                swap_free_kib: 204_796,
            })
        );
        let old = "MemTotal: 1000 kB\nMemFree: 300 kB\nCached: 200 kB\n";
        assert_eq!(meminfo(old).map(|memory| memory.available_kib), Some(500));
        assert_eq!(meminfo("MemFree: 1 kB"), None);
        // A prefix must be the whole field name.
        assert_eq!(
            meminfo("MemTotalX: 5 kB\nMemTotal: 7 kB\nMemFree: 1 kB").map(|m| m.total_kib),
            Some(7)
        );
    }

    #[test]
    fn throttling_flags_decode() {
        let healthy = throttled("throttled=0x0\n").expect("parses");
        assert!(!healthy.any_now() && !healthy.any_since_boot());
        assert!(healthy.words().contains("fine since it started"));

        let weak = throttled("throttled=0x50005").expect("parses");
        assert!(weak.under_voltage_now && weak.throttled_now);
        assert!(!weak.frequency_capped_now && !weak.soft_temperature_limit_now);
        assert!(weak.under_voltage_since_boot && weak.throttled_since_boot);
        assert!(!weak.frequency_capped_since_boot);
        assert!(weak.words().contains("power supply is too weak"));

        let past = throttled("throttled=0x50000").expect("parses");
        assert!(!past.any_now() && past.any_since_boot());
        assert!(past.words().contains("at some point"));

        let hot = Throttled::from_bits(0x8);
        assert!(hot.soft_temperature_limit_now);
        assert!(hot.words().contains("slowing itself down"));
        assert!(Throttled::from_bits(0x80000).words().contains("for heat"));

        assert_eq!(throttled("throttled=12").map(|flags| flags.raw), Some(12));
        assert_eq!(throttled("error=2"), None);
        assert_eq!(throttled("throttled=0xZZ"), None);
    }

    #[test]
    fn ip_addresses_group_by_interface_and_skip_loopback() {
        let text = "1: lo    inet 127.0.0.1/8 scope host lo\\       valid_lft forever\n2: eth0    inet 192.168.1.20/24 brd 192.168.1.255 scope global eth0\n3: wlan0    inet 192.168.1.21/24 brd 192.168.1.255 scope global dynamic wlan0\n3: wlan0    inet 10.0.0.5/8 scope global wlan0\ngarbage\n";
        assert_eq!(
            ip_addresses(text),
            vec![
                Interface {
                    name: "eth0".into(),
                    ipv4: vec!["192.168.1.20".into()]
                },
                Interface {
                    name: "wlan0".into(),
                    ipv4: vec!["192.168.1.21".into(), "10.0.0.5".into()]
                },
            ]
        );
    }

    #[test]
    fn systemctl_units_parse_with_and_without_bullets() {
        let text = "● bluetooth.service loaded failed failed Bluetooth service\nssh.service        loaded active running OpenBSD Secure Shell server\n\n";
        let units = units(text);
        assert_eq!(units.len(), 2);
        assert_eq!(units[0].unit, "bluetooth.service");
        assert_eq!(units[0].active, "failed");
        assert_eq!(units[1].sub, "running");
        assert_eq!(units[1].description, "OpenBSD Secure Shell server");
    }

    #[test]
    fn camera_listings_parse() {
        let text = "Available cameras\n-----------------\n0 : imx708 [4608x2592 10-bit RGGB] (/base/axi/pcie@120000/rp1/i2c@88000/imx708@1a)\n    Modes: 'SRGGB10_CSI2P' : 1536x864 [120.13 fps - (768, 432)/3072x1728 crop]\n1 : ov5647 [2592x1944 10-bit GBRG] (/base/soc/i2c0mux/i2c@1/ov5647@36)\n";
        let found = cameras(text);
        assert_eq!(found.len(), 2);
        assert_eq!(found[0].sensor, "imx708");
        assert_eq!(found[0].detail, "4608x2592 10-bit RGGB");
        assert_eq!(found[1].index, 1);
        assert_eq!(cameras("No cameras available!\n"), []);
    }

    #[test]
    fn os_release_and_serial_console() {
        assert_eq!(
            os_name("NAME=\"Debian\"\nPRETTY_NAME=\"Debian GNU/Linux 12 (bookworm)\"\n").as_deref(),
            Some("Debian GNU/Linux 12 (bookworm)")
        );
        assert!(serial_console(
            "console=serial0,115200 console=tty1 root=PARTUUID=1"
        ));
        assert!(serial_console("console=ttyAMA0,115200"));
        assert!(!serial_console("console=tty1 root=/dev/mmcblk0p2"));
    }

    #[test]
    fn numbers_read_as_words() {
        assert_eq!(duration_words(273_912.0), "3 days 4 hours");
        assert_eq!(duration_words(3_700.0), "1 hour 1 minute");
        assert_eq!(duration_words(125.0), "2 minutes");
        assert_eq!(duration_words(1.0), "1 second");
        assert_eq!(duration_words(-5.0), "0 seconds");
        assert_eq!(bytes_words(6_270_000_000), "6.3 GB");
        assert_eq!(bytes_words(512_000_000), "512 MB");
    }
}
