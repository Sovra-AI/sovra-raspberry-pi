//! The Linux device interfaces: GPIO character devices, I2C and SPI device nodes and
//! serial ports. The `unsafe` ioctls live inside `gpiocdev`, `i2cdev` and `spidev`.
//! On other systems every call says the tool only works on the Pi itself.

#[cfg(target_os = "linux")]
pub use linux::*;

#[cfg(not(target_os = "linux"))]
pub use elsewhere::*;

#[cfg(not(target_os = "linux"))]
mod elsewhere {
    use std::time::Duration;

    use crate::system::{Chip, HwError, LineRef, Probe};

    fn unsupported<T>() -> Result<T, HwError> {
        Err(HwError::Unsupported(
            "This only works on the Raspberry Pi itself (Linux).".into(),
        ))
    }

    pub fn gpio_chips() -> Result<Vec<Chip>, HwError> {
        unsupported()
    }

    pub fn gpio_read(_: &LineRef) -> Result<bool, HwError> {
        unsupported()
    }

    pub fn gpio_write(_: &LineRef, _: bool, _: Duration) -> Result<(), HwError> {
        unsupported()
    }

    pub fn i2c_probe(_: u8, _: u16) -> Result<Probe, HwError> {
        unsupported()
    }

    pub fn uart_exchange(_: &str, _: &[u8]) -> Result<Vec<u8>, HwError> {
        unsupported()
    }

    pub fn spi_exchange(_: &str, _: &[u8], _: u32) -> Result<Vec<u8>, HwError> {
        unsupported()
    }
}

#[cfg(target_os = "linux")]
mod linux {
    use std::io::{Read as _, Write as _};
    use std::os::unix::fs::OpenOptionsExt as _;
    use std::time::{Duration, Instant};

    use gpiocdev::line::{Direction, Value};
    use i2cdev::core::I2CDevice as _;
    use i2cdev::linux::{LinuxI2CDevice, LinuxI2CError};

    use crate::system::{Chip, HwError, Line, LineRef, Probe};

    const CONSUMER: &str = "sovra-pi";

    fn gpio_error(error: &gpiocdev::Error, what: &str) -> HwError {
        let text = error.to_string();
        if text.contains("busy") || text.contains("EBUSY") || text.contains("os error 16") {
            HwError::Busy(format!(
                "{what} is busy: another program or driver is using it."
            ))
        } else if text.contains("ermission") || text.contains("os error 13") {
            HwError::Denied(format!(
                "This account may not use {what}. Add it to the gpio group (sudo usermod -aG gpio \"$USER\"), then sign in again."
            ))
        } else {
            HwError::Other(format!("{what} failed: {text}"))
        }
    }

    pub fn gpio_chips() -> Result<Vec<Chip>, HwError> {
        let paths =
            gpiocdev::chip::chips().map_err(|error| gpio_error(&error, "Listing GPIO chips"))?;
        if paths.is_empty() {
            return Err(HwError::Unsupported(
                "No GPIO chips were found in /dev.".into(),
            ));
        }
        let mut chips = Vec::new();
        for path in paths {
            let what = path.display().to_string();
            let chip =
                gpiocdev::Chip::from_path(&path).map_err(|error| gpio_error(&error, &what))?;
            let info = chip.info().map_err(|error| gpio_error(&error, &what))?;
            let lines = chip
                .line_info_iter()
                .map_err(|error| gpio_error(&error, &what))?
                .filter_map(Result::ok)
                .map(|line| Line {
                    offset: line.offset,
                    name: line.name,
                    used: line.used,
                    consumer: line.consumer,
                    output: line.direction == Direction::Output,
                })
                .collect();
            chips.push(Chip {
                path: what,
                name: info.name,
                label: info.label,
                lines,
            });
        }
        Ok(chips)
    }

    /// The chip and offset for a GPIO code number. Pi kernels name header lines
    /// `GPIO17`; older ones only number them on the `pinctrl-*` chip.
    fn locate(line: &LineRef) -> Result<(std::path::PathBuf, u32), HwError> {
        if let Some(chip) = &line.chip {
            let path = if chip.starts_with('/') {
                chip.clone()
            } else {
                format!("/dev/{chip}")
            };
            return Ok((path.into(), line.gpio));
        }
        if let Some(found) = gpiocdev::find_named_line(&format!("GPIO{}", line.gpio)) {
            return Ok((found.chip, found.info.offset));
        }
        let chips =
            gpiocdev::chip::chips().map_err(|error| gpio_error(&error, "Listing GPIO chips"))?;
        for path in chips {
            let Ok(chip) = gpiocdev::Chip::from_path(&path) else {
                continue;
            };
            let Ok(info) = chip.info() else { continue };
            if info.label.starts_with("pinctrl-") && line.gpio < info.num_lines {
                return Ok((path, line.gpio));
            }
        }
        Err(HwError::Unsupported(format!(
            "GPIO {} was not found on this board.",
            line.gpio
        )))
    }

    pub fn gpio_read(line: &LineRef) -> Result<bool, HwError> {
        let (chip, offset) = locate(line)?;
        let what = format!("GPIO {}", line.gpio);
        let request = gpiocdev::Request::builder()
            .on_chip(&chip)
            .with_consumer(CONSUMER)
            .with_line(offset)
            .as_is()
            .request()
            .map_err(|error| gpio_error(&error, &what))?;
        let value = request
            .value(offset)
            .map_err(|error| gpio_error(&error, &what))?;
        Ok(value == Value::Active)
    }

    pub fn gpio_write(line: &LineRef, high: bool, hold: Duration) -> Result<(), HwError> {
        let (chip, offset) = locate(line)?;
        let what = format!("GPIO {}", line.gpio);
        let value = if high { Value::Active } else { Value::Inactive };
        let request = gpiocdev::Request::builder()
            .on_chip(&chip)
            .with_consumer(CONSUMER)
            .with_line(offset)
            .as_output(value)
            .request()
            .map_err(|error| gpio_error(&error, &what))?;
        std::thread::sleep(hold);
        // Release as an input so the pin is not left driving whatever is wired to it.
        let mut config = request.config();
        config.as_input();
        request
            .reconfigure(&config)
            .map_err(|error| gpio_error(&error, &what))?;
        Ok(())
    }

    /// Probes like `i2cdetect`: a quick write, except a read for the EEPROM and
    /// write-only ranges where a quick write can corrupt a chip.
    pub fn i2c_probe(bus: u8, address: u16) -> Result<Probe, HwError> {
        let path = format!("/dev/i2c-{bus}");
        let mut device = match LinuxI2CDevice::new(&path, address) {
            Ok(device) => device,
            Err(LinuxI2CError::Errno(16)) => return Ok(Probe::InUse),
            Err(LinuxI2CError::Io(error)) => return Err(HwError::from_io(&error, &path)),
            Err(LinuxI2CError::Errno(code)) => {
                return Err(HwError::from_io(
                    &std::io::Error::from_raw_os_error(code),
                    &path,
                ));
            }
        };
        let answered = if (0x30..=0x37).contains(&address) || (0x50..=0x5f).contains(&address) {
            device.smbus_read_byte().is_ok()
        } else {
            device.smbus_write_quick(false).is_ok()
        };
        Ok(if answered {
            Probe::Present
        } else {
            Probe::Absent
        })
    }

    pub fn uart_exchange(device: &str, data: &[u8]) -> Result<Vec<u8>, HwError> {
        use nix::sys::termios::{
            BaudRate, FlushArg, SetArg, SpecialCharacterIndices, cfmakeraw, cfsetspeed, tcflush,
            tcgetattr, tcsetattr,
        };
        let mut port = std::fs::OpenOptions::new()
            .read(true)
            .write(true)
            .custom_flags(nix::libc::O_NOCTTY)
            .open(device)
            .map_err(|error| HwError::from_io(&error, device))?;
        let other = |error: nix::Error| HwError::from_io(&std::io::Error::from(error), device);
        let original = tcgetattr(&port).map_err(other)?;
        let mut raw = original.clone();
        cfmakeraw(&mut raw);
        cfsetspeed(&mut raw, BaudRate::B115200).map_err(other)?;
        raw.control_chars[SpecialCharacterIndices::VMIN as usize] = 0;
        raw.control_chars[SpecialCharacterIndices::VTIME as usize] = 2;
        tcsetattr(&port, SetArg::TCSANOW, &raw).map_err(other)?;
        tcflush(&port, FlushArg::TCIOFLUSH).map_err(other)?;
        let result = (|| {
            port.write_all(data)
                .map_err(|error| HwError::from_io(&error, device))?;
            let mut received = Vec::new();
            let started = Instant::now();
            let mut buffer = [0_u8; 256];
            while received.len() < data.len() && started.elapsed() < Duration::from_millis(1500) {
                match port.read(&mut buffer) {
                    Ok(count) => received.extend_from_slice(&buffer[..count]),
                    Err(error) => return Err(HwError::from_io(&error, device)),
                }
            }
            Ok(received)
        })();
        let _ = tcsetattr(&port, SetArg::TCSANOW, &original);
        result
    }

    pub fn spi_exchange(device: &str, data: &[u8], speed_hz: u32) -> Result<Vec<u8>, HwError> {
        use spidev::{SpiModeFlags, Spidev, SpidevOptions, SpidevTransfer};
        let mut spi = Spidev::open(device).map_err(|error| HwError::from_io(&error, device))?;
        spi.configure(
            &SpidevOptions::new()
                .bits_per_word(8)
                .max_speed_hz(speed_hz)
                .mode(SpiModeFlags::SPI_MODE_0)
                .build(),
        )
        .map_err(|error| HwError::from_io(&error, device))?;
        let mut received = vec![0_u8; data.len()];
        let mut transfer = SpidevTransfer::read_write(data, &mut received);
        spi.transfer(&mut transfer)
            .map_err(|error| HwError::from_io(&error, device))?;
        Ok(received)
    }
}
