//! Everything the tools touch on the Pi goes through [`System`]: files under `/proc`,
//! `/sys` and `/dev`, programs such as `systemctl`, and the GPIO, I2C, SPI and UART
//! devices. Tests swap in [`crate::fake::Fake`], so every tool runs on any computer.

use std::io::{self, Read as _};
use std::path::{Path, PathBuf};
use std::process::{Command, Stdio};
use std::sync::{Arc, Mutex};
use std::time::{Duration, Instant};

use serde::Serialize;

/// A program to run, always with a deadline and an output limit.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct Cmd {
    pub program: String,
    pub args: Vec<String>,
    pub cwd: Option<PathBuf>,
    pub timeout: Duration,
    /// Bytes kept from each of stdout and stderr; the newest bytes win.
    pub keep: usize,
}

impl Cmd {
    pub fn new(program: &str, args: &[&str]) -> Self {
        Self {
            program: program.into(),
            args: args.iter().map(|&arg| arg.into()).collect(),
            cwd: None,
            timeout: Duration::from_secs(15),
            keep: 64 * 1024,
        }
    }

    #[must_use]
    pub fn timeout(mut self, timeout: Duration) -> Self {
        self.timeout = timeout;
        self
    }

    #[must_use]
    pub fn cwd(mut self, cwd: PathBuf) -> Self {
        self.cwd = Some(cwd);
        self
    }

    #[must_use]
    pub fn keep(mut self, keep: usize) -> Self {
        self.keep = keep;
        self
    }

    /// How fakes and logs name the command: program and arguments joined by spaces.
    pub fn key(&self) -> String {
        std::iter::once(self.program.as_str())
            .chain(self.args.iter().map(String::as_str))
            .collect::<Vec<_>>()
            .join(" ")
    }
}

#[derive(Debug, Clone, Default, PartialEq, Eq)]
pub struct Output {
    /// The exit code; `None` when the program was stopped by a signal or the deadline.
    pub code: Option<i32>,
    pub stdout: String,
    pub stderr: String,
    pub timed_out: bool,
    /// Older output was dropped to stay within [`Cmd::keep`].
    pub cut: bool,
}

impl Output {
    pub fn ok(stdout: &str) -> Self {
        Self {
            code: Some(0),
            stdout: stdout.into(),
            ..Self::default()
        }
    }

    pub fn failed(code: i32, stderr: &str) -> Self {
        Self {
            code: Some(code),
            stderr: stderr.into(),
            ..Self::default()
        }
    }

    pub fn success(&self) -> bool {
        self.code == Some(0) && !self.timed_out
    }
}

#[derive(Debug, Clone, Copy, PartialEq, Eq, Serialize)]
pub struct Disk {
    pub total_bytes: u64,
    pub free_bytes: u64,
}

/// One GPIO line as the kernel reports it.
#[derive(Debug, Clone, PartialEq, Eq, Serialize)]
pub struct Line {
    pub offset: u32,
    pub name: String,
    pub used: bool,
    #[serde(skip_serializing_if = "String::is_empty")]
    pub consumer: String,
    pub output: bool,
}

#[derive(Debug, Clone, PartialEq, Eq, Serialize)]
pub struct Chip {
    pub path: String,
    pub name: String,
    pub label: String,
    pub lines: Vec<Line>,
}

/// Which GPIO line to use: its code number (`GPIO17` is 17), optionally on a named chip.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct LineRef {
    pub gpio: u32,
    pub chip: Option<String>,
}

#[derive(Debug, Clone, Copy, PartialEq, Eq, Serialize)]
#[serde(rename_all = "snake_case")]
pub enum Probe {
    /// Something answered at this address.
    Present,
    Absent,
    /// A kernel driver already owns this address (shown as `UU` by `i2cdetect`).
    InUse,
}

/// Why a hardware operation could not run, in words a person can act on.
#[derive(Debug, Clone, PartialEq, Eq)]
pub enum HwError {
    /// This computer has no such device interface (not Linux, or the bus is off).
    Unsupported(String),
    /// The line or device is held by something else.
    Busy(String),
    /// Permission denied: the account is not in the right group.
    Denied(String),
    Other(String),
}

impl std::fmt::Display for HwError {
    fn fmt(&self, f: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
        match self {
            Self::Unsupported(text) | Self::Busy(text) | Self::Denied(text) | Self::Other(text) => {
                f.write_str(text)
            }
        }
    }
}

impl HwError {
    pub fn from_io(error: &io::Error, what: &str) -> Self {
        match error.kind() {
            io::ErrorKind::NotFound => Self::Unsupported(format!("{what} was not found.")),
            io::ErrorKind::PermissionDenied => Self::Denied(format!(
                "This account may not use {what}. Add it to the gpio, i2c, spi or dialout group (sudo usermod -aG gpio,i2c,spi,dialout \"$USER\"), then sign in again."
            )),
            _ if error.raw_os_error() == Some(16) => Self::Busy(format!(
                "{what} is busy: another program or driver is using it."
            )),
            _ => Self::Other(format!("{what} failed: {error}")),
        }
    }
}

pub trait System: Send + Sync {
    /// Reads a small text file such as `/proc/meminfo`.
    fn read(&self, path: &str) -> io::Result<String>;
    fn exists(&self, path: &str) -> bool;
    /// File names in a directory, sorted.
    fn list(&self, dir: &str) -> io::Result<Vec<String>>;
    /// Runs a program to completion or its deadline. `NotFound` means it isn't installed.
    fn run(&self, cmd: &Cmd) -> io::Result<Output>;
    fn disk(&self, path: &str) -> io::Result<Disk>;
    /// The account's home folder.
    fn home(&self) -> Option<PathBuf>;
    /// Whether a path is a folder.
    fn is_dir(&self, path: &Path) -> bool;

    fn gpio_chips(&self) -> Result<Vec<Chip>, HwError>;
    /// Reads a line without changing its direction. `true` is high.
    fn gpio_read(&self, line: &LineRef) -> Result<bool, HwError>;
    /// Drives a line for `hold`, then returns it to an input so nothing stays driven.
    fn gpio_write(&self, line: &LineRef, high: bool, hold: Duration) -> Result<(), HwError>;
    fn i2c_probe(&self, bus: u8, address: u16) -> Result<Probe, HwError>;
    /// Sends `data` out of a serial port at 115200 baud and returns what came back.
    fn uart_exchange(&self, device: &str, data: &[u8]) -> Result<Vec<u8>, HwError>;
    /// One full-duplex SPI transfer; returns the bytes clocked in.
    fn spi_exchange(&self, device: &str, data: &[u8], speed_hz: u32) -> Result<Vec<u8>, HwError>;
}

/// The real Pi.
#[derive(Debug, Clone, Default)]
pub struct Host;

impl System for Host {
    fn read(&self, path: &str) -> io::Result<String> {
        // Proc and sys files are small; cap anyway so a strange file can't fill memory.
        let mut text = String::new();
        std::fs::File::open(path)?
            .take(256 * 1024)
            .read_to_string(&mut text)?;
        Ok(text)
    }

    fn exists(&self, path: &str) -> bool {
        Path::new(path).exists()
    }

    fn list(&self, dir: &str) -> io::Result<Vec<String>> {
        let mut names: Vec<String> = std::fs::read_dir(dir)?
            .filter_map(Result::ok)
            .map(|entry| entry.file_name().to_string_lossy().into_owned())
            .collect();
        names.sort();
        Ok(names)
    }

    fn run(&self, cmd: &Cmd) -> io::Result<Output> {
        run_bounded(cmd)
    }

    fn disk(&self, path: &str) -> io::Result<Disk> {
        let stat = nix::sys::statvfs::statvfs(path).map_err(io::Error::from)?;
        #[allow(
            clippy::useless_conversion,
            reason = "statvfs fields are u32 on 32-bit ARM and u64 elsewhere"
        )]
        let (block, blocks, available) = (
            u64::from(stat.fragment_size()),
            u64::from(stat.blocks()),
            u64::from(stat.blocks_available()),
        );
        Ok(Disk {
            total_bytes: blocks.saturating_mul(block),
            free_bytes: available.saturating_mul(block),
        })
    }

    fn home(&self) -> Option<PathBuf> {
        std::env::var_os("HOME")
            .map(PathBuf::from)
            .filter(|home| home.is_absolute())
    }

    fn is_dir(&self, path: &Path) -> bool {
        path.is_dir()
    }

    fn gpio_chips(&self) -> Result<Vec<Chip>, HwError> {
        crate::hardware::gpio_chips()
    }

    fn gpio_read(&self, line: &LineRef) -> Result<bool, HwError> {
        crate::hardware::gpio_read(line)
    }

    fn gpio_write(&self, line: &LineRef, high: bool, hold: Duration) -> Result<(), HwError> {
        crate::hardware::gpio_write(line, high, hold)
    }

    fn i2c_probe(&self, bus: u8, address: u16) -> Result<Probe, HwError> {
        crate::hardware::i2c_probe(bus, address)
    }

    fn uart_exchange(&self, device: &str, data: &[u8]) -> Result<Vec<u8>, HwError> {
        crate::hardware::uart_exchange(device, data)
    }

    fn spi_exchange(&self, device: &str, data: &[u8], speed_hz: u32) -> Result<Vec<u8>, HwError> {
        crate::hardware::spi_exchange(device, data, speed_hz)
    }
}

/// Keeps the newest `keep` bytes of a stream.
#[derive(Default)]
struct Tail {
    bytes: Vec<u8>,
    cut: bool,
    done: bool,
}

fn drain(mut source: impl io::Read + Send + 'static, keep: usize) -> Arc<Mutex<Tail>> {
    let tail = Arc::new(Mutex::new(Tail::default()));
    let shared = Arc::clone(&tail);
    std::thread::spawn(move || {
        let mut buffer = [0_u8; 8192];
        loop {
            let count = match source.read(&mut buffer) {
                Ok(0) | Err(_) => break,
                Ok(count) => count,
            };
            let Ok(mut tail) = shared.lock() else { break };
            tail.bytes.extend_from_slice(&buffer[..count]);
            if tail.bytes.len() > keep.saturating_mul(2).max(16 * 1024) {
                let excess = tail.bytes.len() - keep;
                tail.bytes.drain(..excess);
                tail.cut = true;
            }
        }
        if let Ok(mut tail) = shared.lock() {
            tail.done = true;
        }
    });
    tail
}

fn take(tail: &Mutex<Tail>, keep: usize) -> (String, bool) {
    let Ok(tail) = tail.lock() else {
        return (String::new(), true);
    };
    let start = tail.bytes.len().saturating_sub(keep);
    (
        String::from_utf8_lossy(&tail.bytes[start..]).into_owned(),
        tail.cut || start > 0,
    )
}

fn finished(tail: &Mutex<Tail>) -> bool {
    tail.lock().map_or(true, |tail| tail.done)
}

/// Runs a program in its own process group with stdin closed. At the deadline the
/// whole group is killed, so a test runner's children don't outlive the tool.
fn run_bounded(cmd: &Cmd) -> io::Result<Output> {
    use std::os::unix::process::CommandExt as _;
    let mut command = Command::new(&cmd.program);
    command
        .args(&cmd.args)
        .stdin(Stdio::null())
        .stdout(Stdio::piped())
        .stderr(Stdio::piped())
        .process_group(0);
    if let Some(cwd) = &cmd.cwd {
        command.current_dir(cwd);
    }
    let mut child = command.spawn()?;
    let stdout = child.stdout.take().map(|out| drain(out, cmd.keep));
    let stderr = child.stderr.take().map(|err| drain(err, cmd.keep));
    let started = Instant::now();
    let mut timed_out = false;
    let status = loop {
        if let Some(status) = child.try_wait()? {
            break Some(status);
        }
        if started.elapsed() >= cmd.timeout {
            timed_out = true;
            kill_group(child.id());
            let _ = child.kill();
            break child.wait().ok();
        }
        std::thread::sleep(Duration::from_millis(20));
    };
    // Background children can keep the pipes open; wait briefly, then use what arrived.
    let settle = Instant::now();
    while settle.elapsed() < Duration::from_millis(500)
        && !(stdout.as_deref().is_none_or(finished) && stderr.as_deref().is_none_or(finished))
    {
        std::thread::sleep(Duration::from_millis(10));
    }
    let (out, out_cut) = stdout.map_or((String::new(), false), |tail| take(&tail, cmd.keep));
    let (err, err_cut) = stderr.map_or((String::new(), false), |tail| take(&tail, cmd.keep));
    Ok(Output {
        code: if timed_out {
            None
        } else {
            status.and_then(|status| status.code())
        },
        stdout: out,
        stderr: err,
        timed_out,
        cut: out_cut || err_cut,
    })
}

fn kill_group(pid: u32) {
    if let Ok(pid) = i32::try_from(pid) {
        let _ = nix::sys::signal::killpg(
            nix::unistd::Pid::from_raw(pid),
            nix::sys::signal::Signal::SIGKILL,
        );
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn commands_are_bounded_in_time_and_output() {
        let host = Host;
        let output = host
            .run(&Cmd::new(
                "sh",
                &["-c", "echo hello; echo oops >&2; exit 3"],
            ))
            .expect("sh runs");
        assert_eq!(output.code, Some(3));
        assert_eq!(output.stdout, "hello\n");
        assert_eq!(output.stderr, "oops\n");
        assert!(!output.success());

        let started = Instant::now();
        let slow = host
            .run(&Cmd::new("sh", &["-c", "sleep 30"]).timeout(Duration::from_millis(300)))
            .expect("sh runs");
        assert!(slow.timed_out);
        assert_eq!(slow.code, None);
        assert!(started.elapsed() < Duration::from_secs(5));

        let noisy = host
            .run(&Cmd::new("sh", &["-c", "yes 0123456789 | head -c 200000; echo END"]).keep(1000))
            .expect("sh runs");
        assert!(noisy.cut);
        assert!(noisy.stdout.len() <= 1000);
        assert!(noisy.stdout.ends_with("END\n"));

        let missing = host.run(&Cmd::new("sovra-pi-no-such-program", &[]));
        assert_eq!(
            missing.expect_err("missing").kind(),
            io::ErrorKind::NotFound
        );
    }

    #[test]
    fn host_reads_files_and_disk_space() {
        let host = Host;
        let disk = host.disk("/").expect("statvfs");
        assert!(disk.total_bytes >= disk.free_bytes);
        assert!(host.read("/no/such/file").is_err());
        assert!(host.exists("/"));
        assert!(host.home().is_some());
    }
}
