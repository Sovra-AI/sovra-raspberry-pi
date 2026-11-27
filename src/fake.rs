//! A pretend Pi for tests: files come from a folder of `/proc`, `/sys` and `/dev`
//! fixtures (or from memory), programs answer with scripted output, and the hardware
//! records what it was asked to do.

use std::collections::BTreeMap;
use std::io;
use std::path::{Path, PathBuf};
use std::sync::Mutex;
use std::time::Duration;

use crate::system::{Chip, Cmd, Disk, HwError, LineRef, Output, Probe, System};

#[derive(Debug, Default)]
pub struct Fake {
    /// Files are read from here, as if it were `/`.
    pub root: Option<PathBuf>,
    pub files: BTreeMap<String, String>,
    /// Keyed by [`Cmd::key`]; anything else is "not installed".
    pub commands: BTreeMap<String, Output>,
    pub disk: Option<Disk>,
    pub home: Option<PathBuf>,
    pub dirs: Vec<PathBuf>,
    pub chips: Vec<Chip>,
    /// GPIO numbers that read high.
    pub high: Vec<u32>,
    /// I2C addresses that answer, and ones a driver owns.
    pub i2c_present: Vec<u16>,
    pub i2c_in_use: Vec<u16>,
    /// UART and SPI wired back to themselves.
    pub loopback: bool,
    /// What was run or driven, in order.
    pub log: Mutex<Vec<String>>,
}

impl Fake {
    pub fn from_dir(root: impl Into<PathBuf>) -> Self {
        Self {
            root: Some(root.into()),
            ..Self::default()
        }
    }

    /// A healthy Pi 5 on Wi-Fi with I2C, SPI, the serial port and a Camera Module 3,
    /// from `tests/fixtures/pi-5`. It once ran short of power since starting.
    pub fn pi5() -> Self {
        const COMMANDS: [(&str, &str); 7] = [
            (
                "ip -o -4 addr show",
                include_str!("../tests/fixtures/pi-5/commands/ip-addr.txt"),
            ),
            (
                "systemctl list-units --type=service --state=failed --no-legend --plain --no-pager",
                include_str!("../tests/fixtures/pi-5/commands/systemctl-failed.txt"),
            ),
            (
                "systemctl list-units --type=service --state=running --no-legend --plain --no-pager",
                include_str!("../tests/fixtures/pi-5/commands/systemctl-running.txt"),
            ),
            (
                "rpicam-hello --list-cameras",
                include_str!("../tests/fixtures/pi-5/commands/rpicam-hello.txt"),
            ),
            (
                "journalctl --no-pager --quiet -o short-iso -n 50",
                include_str!("../tests/fixtures/pi-5/commands/journalctl.txt"),
            ),
            (
                "vcgencmd get_throttled",
                include_str!("../tests/fixtures/pi-5/commands/vcgencmd-get_throttled.txt"),
            ),
            (
                "id -nG",
                include_str!("../tests/fixtures/pi-5/commands/id.txt"),
            ),
        ];
        let mut fake = Self::from_dir(concat!(env!("CARGO_MANIFEST_DIR"), "/tests/fixtures/pi-5"));
        for (key, text) in COMMANDS {
            fake = fake.command(key, Output::ok(text));
        }
        fake.disk = Some(Disk {
            total_bytes: 31_000_000_000,
            free_bytes: 20_400_000_000,
        });
        fake.home = Some(PathBuf::from("/home/ada"));
        fake.chips = vec![Chip {
            path: "/dev/gpiochip0".into(),
            name: "gpiochip0".into(),
            label: "pinctrl-rp1".into(),
            lines: (0..54)
                .map(|offset| crate::system::Line {
                    offset,
                    name: format!("GPIO{offset}"),
                    used: false,
                    consumer: String::new(),
                    output: false,
                })
                .collect(),
        }];
        fake
    }

    #[must_use]
    pub fn file(mut self, path: &str, text: &str) -> Self {
        self.files.insert(path.into(), text.into());
        self
    }

    #[must_use]
    pub fn command(mut self, key: &str, output: Output) -> Self {
        self.commands.insert(key.into(), output);
        self
    }

    pub fn ran(&self) -> Vec<String> {
        self.log.lock().map(|log| log.clone()).unwrap_or_default()
    }

    fn note(&self, entry: String) {
        if let Ok(mut log) = self.log.lock() {
            log.push(entry);
        }
    }

    fn on_disk(&self, path: &str) -> Option<PathBuf> {
        self.root
            .as_ref()
            .map(|root| root.join(path.trim_start_matches('/')))
    }
}

impl System for Fake {
    fn read(&self, path: &str) -> io::Result<String> {
        if let Some(text) = self.files.get(path) {
            return Ok(text.clone());
        }
        match self.on_disk(path) {
            Some(file) => std::fs::read_to_string(file),
            None => Err(io::ErrorKind::NotFound.into()),
        }
    }

    fn exists(&self, path: &str) -> bool {
        self.files.contains_key(path)
            || self
                .files
                .keys()
                .any(|file| file.starts_with(&format!("{}/", path.trim_end_matches('/'))))
            || self.on_disk(path).is_some_and(|file| file.exists())
    }

    fn list(&self, dir: &str) -> io::Result<Vec<String>> {
        let prefix = format!("{}/", dir.trim_end_matches('/'));
        let mut names: Vec<String> = self
            .files
            .keys()
            .filter_map(|file| file.strip_prefix(&prefix))
            .map(|rest| rest.split('/').next().unwrap_or(rest).to_owned())
            .collect();
        if let Some(folder) = self.on_disk(dir)
            && let Ok(entries) = std::fs::read_dir(folder)
        {
            names.extend(
                entries
                    .filter_map(Result::ok)
                    .map(|entry| entry.file_name().to_string_lossy().into_owned()),
            );
        }
        if names.is_empty() && !self.exists(dir) {
            return Err(io::ErrorKind::NotFound.into());
        }
        names.sort();
        names.dedup();
        Ok(names)
    }

    fn run(&self, cmd: &Cmd) -> io::Result<Output> {
        let key = cmd.key();
        self.note(format!("run {key}"));
        self.commands
            .get(&key)
            .cloned()
            .ok_or_else(|| io::ErrorKind::NotFound.into())
    }

    fn disk(&self, _: &str) -> io::Result<Disk> {
        self.disk.ok_or_else(|| io::ErrorKind::Unsupported.into())
    }

    fn home(&self) -> Option<PathBuf> {
        self.home.clone()
    }

    fn is_dir(&self, path: &Path) -> bool {
        self.dirs.iter().any(|dir| dir == path)
    }

    fn gpio_chips(&self) -> Result<Vec<Chip>, HwError> {
        if self.chips.is_empty() {
            Err(HwError::Unsupported(
                "No GPIO chips were found in /dev.".into(),
            ))
        } else {
            Ok(self.chips.clone())
        }
    }

    fn gpio_read(&self, line: &LineRef) -> Result<bool, HwError> {
        self.note(format!("read GPIO {}", line.gpio));
        Ok(self.high.contains(&line.gpio))
    }

    fn gpio_write(&self, line: &LineRef, high: bool, hold: Duration) -> Result<(), HwError> {
        self.note(format!(
            "write GPIO {} {} for {} ms then input",
            line.gpio,
            if high { "high" } else { "low" },
            hold.as_millis()
        ));
        Ok(())
    }

    fn i2c_probe(&self, bus: u8, address: u16) -> Result<Probe, HwError> {
        if !self.exists(&format!("/dev/i2c-{bus}")) {
            return Err(HwError::Unsupported(format!(
                "/dev/i2c-{bus} was not found."
            )));
        }
        Ok(if self.i2c_in_use.contains(&address) {
            Probe::InUse
        } else if self.i2c_present.contains(&address) {
            Probe::Present
        } else {
            Probe::Absent
        })
    }

    fn uart_exchange(&self, device: &str, data: &[u8]) -> Result<Vec<u8>, HwError> {
        self.note(format!("uart {device} {} bytes", data.len()));
        Ok(if self.loopback {
            data.to_vec()
        } else {
            Vec::new()
        })
    }

    fn spi_exchange(&self, device: &str, data: &[u8], _: u32) -> Result<Vec<u8>, HwError> {
        self.note(format!("spi {device} {} bytes", data.len()));
        Ok(if self.loopback {
            data.to_vec()
        } else {
            vec![0; data.len()]
        })
    }
}
