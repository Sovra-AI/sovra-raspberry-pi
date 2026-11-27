//! Health, services, logs and the whole-Pi self test. All of them only read.

use std::fmt::Write as _;
use std::time::Duration;

use serde::Serialize;
use serde_json::json;

use super::{Args, Done, Failed, Outcome, valid_unit};
use crate::boards::{Board, board_from_model};
use crate::bound;
use crate::parse::{self, Interface, Load, Memory, Throttled};
use crate::system::{Cmd, Disk, HwError, System};

const MODEL_FILES: [&str; 2] = [
    "/proc/device-tree/model",
    "/sys/firmware/devicetree/base/model",
];

/// The model the firmware reports, such as "Raspberry Pi 5 Model B Rev 1.0".
pub fn model(system: &dyn System) -> Option<String> {
    MODEL_FILES
        .iter()
        .find_map(|path| system.read(path).ok().and_then(|text| parse::model(&text)))
}

/// Everything `health` reports, read once so `self_test` can judge the same numbers.
struct Snapshot {
    model: Option<String>,
    board: Option<&'static Board>,
    os: Option<String>,
    hostname: Option<String>,
    uptime: Option<f64>,
    temperature: Option<f64>,
    throttled: Result<Throttled, String>,
    memory: Option<Memory>,
    disk: Option<Disk>,
    load: Option<Load>,
    cpus: usize,
    interfaces: Vec<Interface>,
}

fn read_with(
    system: &dyn System,
    path: &str,
    parse: impl Fn(&str) -> Option<String>,
) -> Option<String> {
    system.read(path).ok().and_then(|text| parse(&text))
}

fn throttled(system: &dyn System) -> Result<Throttled, String> {
    match system.run(&Cmd::new("vcgencmd", &["get_throttled"]).timeout(Duration::from_secs(5))) {
        Ok(output) if output.success() => parse::throttled(&output.stdout)
            .ok_or_else(|| "vcgencmd gave an answer I couldn't read.".to_owned()),
        Ok(output) => Err(format!(
            "vcgencmd could not read the power flags: {}",
            output.stderr.trim()
        )),
        Err(_) => Err("vcgencmd is not installed, so power flags can't be read.".to_owned()),
    }
}

fn temperature(system: &dyn System) -> Option<f64> {
    // Thermal zone 0 is the main chip on every Pi; vcgencmd covers kernels without it.
    system
        .read("/sys/class/thermal/thermal_zone0/temp")
        .ok()
        .and_then(|text| parse::temperature(&text))
        .or_else(|| {
            let output = system
                .run(&Cmd::new("vcgencmd", &["measure_temp"]).timeout(Duration::from_secs(5)))
                .ok()?;
            parse::measure_temp(&output.stdout)
        })
}

fn interfaces(system: &dyn System) -> Vec<Interface> {
    system
        .run(&Cmd::new("ip", &["-o", "-4", "addr", "show"]).timeout(Duration::from_secs(5)))
        .ok()
        .filter(crate::system::Output::success)
        .map(|output| parse::ip_addresses(&output.stdout))
        .unwrap_or_default()
}

fn snapshot(system: &dyn System) -> Snapshot {
    let model = model(system);
    Snapshot {
        board: model.as_deref().and_then(board_from_model),
        model,
        os: read_with(system, "/etc/os-release", parse::os_name),
        hostname: read_with(system, "/proc/sys/kernel/hostname", |text| {
            let name = text.trim();
            (!name.is_empty()).then(|| name.chars().take(64).collect())
        }),
        uptime: system
            .read("/proc/uptime")
            .ok()
            .and_then(|text| parse::uptime(&text)),
        temperature: temperature(system),
        throttled: throttled(system),
        memory: system
            .read("/proc/meminfo")
            .ok()
            .and_then(|text| parse::meminfo(&text)),
        disk: system.disk("/").ok(),
        load: system
            .read("/proc/loadavg")
            .ok()
            .and_then(|text| parse::load(&text)),
        cpus: system
            .read("/proc/cpuinfo")
            .map_or(0, |text| parse::cpu_count(&text)),
        interfaces: interfaces(system),
    }
}

fn temperature_words(celsius: f64) -> &'static str {
    if celsius >= 80.0 {
        "hot"
    } else if celsius >= 70.0 {
        "warm"
    } else {
        "fine"
    }
}

pub fn health(system: &dyn System) -> Outcome {
    let snap = snapshot(system);
    if snap.model.is_none() && snap.uptime.is_none() {
        return Err(Failed::new(
            "This doesn't look like a Raspberry Pi: it reports no model and no uptime. Run sovra-pi on the Pi itself.",
        ));
    }
    let mut parts = vec![format!(
        "{} is on",
        snap.model.as_deref().unwrap_or("This computer")
    )];
    if let Some(uptime) = snap.uptime {
        parts[0] = format!(
            "{} and has been for {}",
            parts[0],
            parse::duration_words(uptime)
        );
    }
    if let Some(celsius) = snap.temperature {
        parts.push(format!(
            "its chip is {celsius:.0} °C ({})",
            temperature_words(celsius)
        ));
    }
    if let Some(memory) = snap.memory {
        parts.push(format!(
            "{} of {} memory free",
            parse::bytes_words(memory.available_kib * 1024),
            parse::bytes_words(memory.total_kib * 1024)
        ));
    }
    if let Some(disk) = snap.disk {
        parts.push(format!(
            "{} of {} storage free",
            parse::bytes_words(disk.free_bytes),
            parse::bytes_words(disk.total_bytes)
        ));
    }
    let mut summary = format!("{}.", parts.join(", "));
    match &snap.throttled {
        Ok(flags) => {
            summary.push(' ');
            summary.push_str(flags.words());
        }
        Err(problem) => {
            summary.push(' ');
            summary.push_str(problem);
        }
    }
    if let Some(first) = snap.interfaces.first().and_then(|interface| {
        interface
            .ipv4
            .first()
            .map(|address| format!("{address} ({})", interface.name))
    }) {
        let _ = write!(summary, " Its network address is {first}.");
    } else {
        summary.push_str(" It has no network address.");
    }
    let throttled = match &snap.throttled {
        Ok(flags) => json!({"flags": flags, "words": flags.words()}),
        Err(problem) => json!({"unknown": problem}),
    };
    Ok(Done::new(
        summary,
        json!({
            "model": snap.model,
            "board": snap.board.map(|board| board.id),
            "os": snap.os,
            "hostname": snap.hostname,
            "uptime_seconds": snap.uptime,
            "uptime": snap.uptime.map(parse::duration_words),
            "temperature_c": snap.temperature,
            "throttled": throttled,
            "memory": snap.memory.map(|memory| json!({
                "total_bytes": memory.total_kib * 1024,
                "available_bytes": memory.available_kib * 1024,
                "swap_total_bytes": memory.swap_total_kib * 1024,
                "swap_free_bytes": memory.swap_free_kib * 1024,
            })),
            "disk": snap.disk,
            "load": snap.load,
            "cpus": snap.cpus,
            "interfaces": snap.interfaces,
            "sovra_pi_version": env!("CARGO_PKG_VERSION"),
        }),
    ))
}

fn systemctl(
    system: &dyn System,
    user: bool,
    args: &[&str],
) -> Result<crate::system::Output, Failed> {
    let mut all: Vec<&str> = Vec::with_capacity(args.len() + 1);
    if user {
        all.push("--user");
    }
    all.extend_from_slice(args);
    system
        .run(&Cmd::new("systemctl", &all).timeout(Duration::from_secs(20)))
        .map_err(|_| {
            Failed::new(
                "systemctl was not found. This needs Raspberry Pi OS or another Linux with systemd.",
            )
        })
}

fn list_units(system: &dyn System, state: &str) -> Result<Vec<parse::Unit>, Failed> {
    let output = systemctl(
        system,
        false,
        &[
            "list-units",
            "--type=service",
            &format!("--state={state}"),
            "--no-legend",
            "--plain",
            "--no-pager",
        ],
    )?;
    if !output.success() {
        return Err(Failed::new(format!(
            "systemctl couldn't list services: {}",
            output.stderr.trim()
        )));
    }
    Ok(parse::units(&output.stdout))
}

pub fn services(system: &dyn System) -> Outcome {
    let failed = list_units(system, "failed")?;
    let running = list_units(system, "running")?;
    let names = |units: &[parse::Unit]| {
        units
            .iter()
            .map(|unit| unit.unit.as_str())
            .collect::<Vec<_>>()
            .join(", ")
    };
    let summary = match failed.len() {
        0 => format!("No services have failed. {} are running.", running.len()),
        1 => format!(
            "1 service has failed: {}. {} are running.",
            names(&failed),
            running.len()
        ),
        count => format!(
            "{count} services have failed: {}. {} are running.",
            names(&failed),
            running.len()
        ),
    };
    Ok(Done::new(
        summary,
        json!({"failed": failed, "running": running}),
    ))
}

pub fn logs(system: &dyn System, args: &Args<'_>) -> Outcome {
    let lines = args.number("lines", 50, 200)?;
    if lines == 0 {
        return Err(Failed::new("lines must be a whole number from 1 to 200."));
    }
    let user = args.flag("user")?;
    let unit = args.text("unit")?;
    if let Some(unit) = unit
        && !valid_unit(unit)
    {
        return Err(Failed::new(format!(
            "\"{unit}\" isn't a service name. Use a name such as ssh.service."
        )));
    }
    let count = lines.to_string();
    let mut command: Vec<&str> = vec!["--no-pager", "--quiet", "-o", "short-iso", "-n", &count];
    if user {
        command.push("--user");
    }
    if let Some(unit) = unit {
        command.extend(["-u", unit]);
    }
    if args.flag("errors_only")? {
        command.extend(["-p", "warning"]);
    }
    let output = system
        .run(&Cmd::new("journalctl", &command).timeout(Duration::from_secs(20)))
        .map_err(|_| Failed::new("journalctl was not found, so the system log can't be read."))?;
    if !output.success() && output.stdout.trim().is_empty() {
        let reason = output.stderr.trim();
        let message = if reason.contains("ermission") || reason.contains("No journal files") {
            "This account can't read the system log. Add it to the adm group (sudo usermod -aG adm \"$USER\"), then sign in again.".to_owned()
        } else {
            format!("journalctl couldn't read the log: {reason}")
        };
        return Err(Failed::new(message));
    }
    let text = parse_lines(&output.stdout);
    let shown = text.lines().count();
    let about = unit.map_or_else(|| "the system".to_owned(), ToOwned::to_owned);
    let summary = if shown == 0 {
        format!("There are no log lines for {about}.")
    } else {
        format!("The newest {shown} log lines for {about}.")
    };
    let (text, cut) = bound::tail(&text, bound::TEXT_TAIL);
    Ok(Done::new(
        summary,
        json!({"unit": unit, "lines": shown, "text": text, "cut": cut}),
    ))
}

fn parse_lines(text: &str) -> String {
    bound::clean(text)
        .lines()
        .filter(|line| !line.trim().is_empty() && !line.starts_with("-- "))
        .collect::<Vec<_>>()
        .join("\n")
}

#[derive(Debug, Clone, Copy, PartialEq, Eq, Serialize)]
#[serde(rename_all = "snake_case")]
pub enum Status {
    Pass,
    Warn,
    Fail,
}

#[derive(Debug, Clone, Serialize)]
struct Check {
    name: &'static str,
    status: Status,
    detail: String,
    #[serde(skip_serializing_if = "String::is_empty")]
    fix: String,
}

impl Check {
    fn new(
        name: &'static str,
        status: Status,
        detail: impl Into<String>,
        fix: impl Into<String>,
    ) -> Self {
        Self {
            name,
            status,
            detail: detail.into(),
            fix: fix.into(),
        }
    }

    fn pass(name: &'static str, detail: impl Into<String>) -> Self {
        Self::new(name, Status::Pass, detail, "")
    }
}

fn board_check(snap: &Snapshot) -> Check {
    match (&snap.model, snap.board) {
        (Some(model), Some(board)) => Check::pass("board", format!("{model} ({})", board.name)),
        (Some(model), None) if model.starts_with("Raspberry Pi") => Check::new(
            "board",
            Status::Warn,
            format!("{model}: a Raspberry Pi this version doesn't know yet."),
            "Update sovra-pi to the newest release.",
        ),
        (Some(model), None) => Check::new(
            "board",
            Status::Fail,
            format!("This computer says it is a {model}, not a Raspberry Pi."),
            "Run sovra-pi on the Raspberry Pi itself.",
        ),
        (None, _) => Check::new(
            "board",
            Status::Fail,
            "This computer doesn't report a Raspberry Pi model.",
            "Run sovra-pi on the Raspberry Pi itself.",
        ),
    }
}

fn power_check(snap: &Snapshot) -> Check {
    const SUPPLY: &str = "Use the official Raspberry Pi power supply (27 W for a Pi 5) with its own cable, and unplug power-hungry USB devices.";
    const COOLING: &str = "Give it more air: a case with holes, a heatsink or a small fan.";
    match &snap.throttled {
        Err(problem) => Check::new(
            "power",
            Status::Warn,
            problem.clone(),
            "Install the Raspberry Pi tools: sudo apt install -y raspi-utils (or libraspberrypi-bin on older systems).",
        ),
        Ok(flags) if flags.under_voltage_now => {
            Check::new("power", Status::Fail, flags.words(), SUPPLY)
        }
        Ok(flags) if flags.any_now() => Check::new("power", Status::Warn, flags.words(), COOLING),
        Ok(flags) if flags.under_voltage_since_boot => {
            Check::new("power", Status::Warn, flags.words(), SUPPLY)
        }
        Ok(flags) if flags.any_since_boot() => {
            Check::new("power", Status::Warn, flags.words(), COOLING)
        }
        Ok(flags) => Check::pass("power", flags.words()),
    }
}

fn temperature_check(snap: &Snapshot) -> Check {
    const FIX: &str = "Give it more air: a case with holes, a heatsink or a small fan, and keep it out of the sun.";
    match snap.temperature {
        None => Check::new(
            "temperature",
            Status::Warn,
            "The chip temperature isn't reported.",
            "",
        ),
        Some(celsius) if celsius >= 80.0 => Check::new(
            "temperature",
            Status::Fail,
            format!("The chip is {celsius:.0} °C: hot enough to slow down."),
            FIX,
        ),
        Some(celsius) if celsius >= 70.0 => Check::new(
            "temperature",
            Status::Warn,
            format!("The chip is {celsius:.0} °C: warm."),
            FIX,
        ),
        Some(celsius) => Check::pass("temperature", format!("The chip is {celsius:.0} °C.")),
    }
}

fn storage_check(snap: &Snapshot) -> Check {
    const FIX: &str = "Delete files you don't need, or run sudo apt clean to remove saved installers. A bigger SD card helps for good.";
    match snap.disk {
        None => Check::new("storage", Status::Warn, "Free space isn't reported.", ""),
        Some(disk) if disk.free_bytes < 500_000_000 => Check::new(
            "storage",
            Status::Fail,
            format!(
                "Only {} free: nearly full.",
                parse::bytes_words(disk.free_bytes)
            ),
            FIX,
        ),
        Some(disk) if disk.free_bytes < 2_000_000_000 => Check::new(
            "storage",
            Status::Warn,
            format!(
                "{} free of {}: getting full.",
                parse::bytes_words(disk.free_bytes),
                parse::bytes_words(disk.total_bytes)
            ),
            FIX,
        ),
        Some(disk) => Check::pass(
            "storage",
            format!(
                "{} free of {}.",
                parse::bytes_words(disk.free_bytes),
                parse::bytes_words(disk.total_bytes)
            ),
        ),
    }
}

fn memory_check(snap: &Snapshot) -> Check {
    match snap.memory {
        None => Check::new("memory", Status::Warn, "Memory isn't reported.", ""),
        Some(memory) if memory.available_kib * 10 < memory.total_kib => Check::new(
            "memory",
            Status::Warn,
            format!(
                "Only {} of {} memory is free.",
                parse::bytes_words(memory.available_kib * 1024),
                parse::bytes_words(memory.total_kib * 1024)
            ),
            "Close programs you don't need, or restart the Pi.",
        ),
        Some(memory) => Check::pass(
            "memory",
            format!(
                "{} of {} free.",
                parse::bytes_words(memory.available_kib * 1024),
                parse::bytes_words(memory.total_kib * 1024)
            ),
        ),
    }
}

fn network_check(snap: &Snapshot) -> Check {
    let addresses: Vec<String> = snap
        .interfaces
        .iter()
        .flat_map(|interface| {
            interface
                .ipv4
                .iter()
                .map(move |address| format!("{address} ({})", interface.name))
        })
        .collect();
    if addresses.is_empty() {
        Check::new(
            "network",
            Status::Warn,
            "No network address.",
            "Check the Wi-Fi settings or the network cable.",
        )
    } else {
        Check::pass("network", addresses.join(", "))
    }
}

fn gpio_check(system: &dyn System) -> Check {
    match system.gpio_chips() {
        Ok(chips) => Check::pass(
            "gpio",
            format!(
                "{} GPIO chip{} with {} lines.",
                chips.len(),
                if chips.len() == 1 { "" } else { "s" },
                chips.iter().map(|chip| chip.lines.len()).sum::<usize>()
            ),
        ),
        Err(HwError::Denied(text)) => Check::new(
            "gpio",
            Status::Fail,
            "This account may not use the GPIO pins.",
            text,
        ),
        Err(error) => Check::new(
            "gpio",
            Status::Fail,
            error.to_string(),
            "Use Raspberry Pi OS from 2023 or newer, which has the GPIO character devices.",
        ),
    }
}

fn interface_check(
    system: &dyn System,
    name: &'static str,
    device: &str,
    label: &str,
    fix: &str,
) -> Check {
    if system.exists(device) {
        Check::pass(name, format!("{label} is on ({device})."))
    } else {
        Check::new(name, Status::Warn, format!("{label} is switched off."), fix)
    }
}

fn serial_check(system: &dyn System) -> Check {
    let console = system
        .read("/proc/cmdline")
        .is_ok_and(|cmdline| parse::serial_console(&cmdline));
    if console {
        Check::new(
            "serial",
            Status::Warn,
            "The serial port is used for a login console, so projects can't use it.",
            "Switch the console off and keep the port: sudo raspi-config nonint do_serial_cons 1 && sudo raspi-config nonint do_serial_hw 0, then restart.",
        )
    } else {
        interface_check(
            system,
            "serial",
            "/dev/serial0",
            "The serial port (pins 8 and 10)",
            "Turn it on: sudo raspi-config nonint do_serial_hw 0, then restart.",
        )
    }
}

fn camera_check(system: &dyn System) -> Check {
    match super::buses::list_cameras(system) {
        Ok(cameras) if cameras.is_empty() => Check::pass(
            "camera",
            "No camera is connected. That's fine unless you have one.",
        ),
        Ok(cameras) => Check::pass(
            "camera",
            cameras
                .iter()
                .map(super::buses::camera_words)
                .collect::<Vec<_>>()
                .join(", "),
        ),
        Err(failed) => Check::new(
            "camera",
            Status::Warn,
            failed.message,
            "Install the camera programs: sudo apt install -y rpicam-apps",
        ),
    }
}

fn services_check(system: &dyn System) -> Check {
    match list_units(system, "failed") {
        Ok(failed) if failed.is_empty() => Check::pass("services", "No services have failed."),
        Ok(failed) => Check::new(
            "services",
            Status::Warn,
            format!(
                "Failed: {}.",
                failed
                    .iter()
                    .map(|unit| unit.unit.as_str())
                    .collect::<Vec<_>>()
                    .join(", ")
            ),
            "Read its logs (the logs tool with that unit), then restart it.",
        ),
        Err(failed) => Check::new("services", Status::Warn, failed.message, ""),
    }
}

fn groups_check(system: &dyn System) -> Check {
    const WANTED: [&str; 5] = ["gpio", "i2c", "spi", "dialout", "video"];
    let Ok(output) = system.run(&Cmd::new("id", &["-nG"]).timeout(Duration::from_secs(5))) else {
        return Check::new(
            "groups",
            Status::Warn,
            "Couldn't read this account's groups.",
            "",
        );
    };
    let have: Vec<&str> = output.stdout.split_whitespace().collect();
    let missing: Vec<&str> = WANTED
        .iter()
        .copied()
        .filter(|group| !have.contains(group))
        .collect();
    if missing.is_empty() {
        Check::pass("groups", "This account may use the pins, buses and camera.")
    } else {
        Check::new(
            "groups",
            Status::Warn,
            format!("This account isn't in the {} group(s).", missing.join(", ")),
            format!(
                "sudo usermod -aG {} \"$USER\", then sign in again.",
                missing.join(",")
            ),
        )
    }
}

pub fn self_test(system: &dyn System) -> Outcome {
    let snap = snapshot(system);
    let checks = vec![
        board_check(&snap),
        power_check(&snap),
        temperature_check(&snap),
        storage_check(&snap),
        memory_check(&snap),
        network_check(&snap),
        gpio_check(system),
        groups_check(system),
        interface_check(
            system,
            "i2c",
            "/dev/i2c-1",
            "I2C (pins 3 and 5)",
            "Turn it on: sudo raspi-config nonint do_i2c 0",
        ),
        interface_check(
            system,
            "spi",
            "/dev/spidev0.0",
            "SPI (pins 19, 21, 23, 24 and 26)",
            "Turn it on: sudo raspi-config nonint do_spi 0",
        ),
        serial_check(system),
        camera_check(system),
        services_check(system),
    ];
    let count = |status: Status| checks.iter().filter(|check| check.status == status).count();
    let (passed, warned, failed) = (
        count(Status::Pass),
        count(Status::Warn),
        count(Status::Fail),
    );
    let mut summary = format!(
        "{passed} of {} checks passed, {warned} need attention and {failed} failed.",
        checks.len()
    );
    if let Some(worst) = checks
        .iter()
        .find(|check| check.status == Status::Fail)
        .or_else(|| checks.iter().find(|check| check.status == Status::Warn))
    {
        let _ = write!(summary, " First: {} — {}", worst.name, worst.detail);
    }
    Ok(Done::new(
        summary,
        json!({
            "passed": passed,
            "warnings": warned,
            "failed": failed,
            "checks": checks,
            "model": snap.model,
            "sovra_pi_version": env!("CARGO_PKG_VERSION"),
        }),
    ))
}

#[cfg(test)]
mod tests {
    use serde_json::json;

    use crate::fake::Fake;
    use crate::system::Output;
    use crate::tools::call;

    #[test]
    fn health_reads_the_whole_pi_in_plain_words() {
        let done = call(&Fake::pi5(), "health", &json!({})).expect("health");
        assert_eq!(
            done.summary,
            "Raspberry Pi 5 Model B Rev 1.0 is on and has been for 3 days 4 hours, its chip is 52 °C (fine), 6.3 GB of 8.4 GB memory free, 20.4 GB of 31.0 GB storage free. Power dipped too low at some point since it started. A better power supply would help. Its network address is 192.168.1.42 (wlan0)."
        );
        assert_eq!(done.data["board"], "pi-5");
        assert_eq!(done.data["cpus"], 4);
        assert_eq!(done.data["hostname"], "garden-pi");
        assert_eq!(done.data["os"], "Debian GNU/Linux 12 (bookworm)");
        assert_eq!(done.data["throttled"]["flags"]["raw"], 0x50000);
        assert_eq!(done.data["load"]["one"], 0.52);
        let error = call(&Fake::default(), "health", &json!({})).expect_err("not a pi");
        assert!(error.message.contains("Run sovra-pi on the Pi"));
    }

    #[test]
    fn services_and_logs_are_listed() {
        let done = call(&Fake::pi5(), "services", &json!({})).expect("services");
        assert_eq!(
            done.summary,
            "1 service has failed: rpi-display-backlight.service. 6 are running."
        );
        let done = call(&Fake::pi5(), "logs", &json!({})).expect("logs");
        assert_eq!(done.summary, "The newest 3 log lines for the system.");
        assert!(
            done.data["text"]
                .as_str()
                .expect("text")
                .ends_with("ED25519 SHA256:abc")
        );

        let fake = Fake::default().command(
            "journalctl --no-pager --quiet -o short-iso -n 20 --user -u app.service -p warning",
            Output::ok("-- No entries --\n"),
        );
        let done = call(
            &fake,
            "logs",
            &json!({"unit": "app.service", "lines": 20, "user": true, "errors_only": true}),
        )
        .expect("user logs");
        assert_eq!(done.summary, "There are no log lines for app.service.");
        assert!(call(&fake, "logs", &json!({"unit": "a b"})).is_err());
        assert!(call(&fake, "logs", &json!({"lines": 0})).is_err());
        let denied = Fake::default().command(
            "journalctl --no-pager --quiet -o short-iso -n 50",
            Output::failed(
                1,
                "No journal files were opened due to insufficient permissions.",
            ),
        );
        let error = call(&denied, "logs", &json!({})).expect_err("denied");
        assert!(error.message.contains("adm group"));
    }

    fn statuses(fake: &Fake) -> Vec<(String, String)> {
        let done = call(fake, "self_test", &json!({})).expect("self test");
        done.data["checks"]
            .as_array()
            .expect("checks")
            .iter()
            .map(|check| {
                (
                    check["name"].as_str().expect("name").to_owned(),
                    check["status"].as_str().expect("status").to_owned(),
                )
            })
            .collect()
    }

    #[test]
    fn self_test_passes_warns_and_fails_with_fixes() {
        let healthy = statuses(&Fake::pi5());
        let warned: Vec<_> = healthy
            .iter()
            .filter(|(_, status)| status != "pass")
            .map(|(name, _)| name.as_str())
            .collect();
        assert_eq!(warned, ["power", "services"]);
        assert_eq!(healthy.len(), 13);

        let mut broken = Fake::pi5()
            .file("/sys/class/thermal/thermal_zone0/temp", "83000")
            .file("/proc/cmdline", "console=serial0,115200 console=tty1")
            .command("vcgencmd get_throttled", Output::ok("throttled=0x50005"))
            .command("id -nG", Output::ok("ada sudo"));
        broken.chips.clear();
        broken.disk = Some(crate::system::Disk {
            total_bytes: 8_000_000_000,
            free_bytes: 100_000_000,
        });
        let done = call(&broken, "self_test", &json!({})).expect("self test");
        let failed: Vec<_> = done.data["checks"]
            .as_array()
            .expect("checks")
            .iter()
            .filter(|check| check["status"] == "fail")
            .map(|check| check["name"].as_str().expect("name"))
            .collect();
        assert_eq!(failed, ["power", "temperature", "storage", "gpio"]);
        assert!(
            done.summary
                .starts_with("6 of 13 checks passed, 3 need attention and 4 failed. First: power"),
            "{}",
            done.summary
        );
        for check in done.data["checks"].as_array().expect("checks") {
            if check["status"] != "pass" {
                assert!(
                    check["fix"].as_str().is_some_and(|fix| !fix.is_empty()),
                    "{check}"
                );
            }
        }
        let groups = &done.data["checks"][7];
        assert!(
            groups["fix"]
                .as_str()
                .expect("fix")
                .contains("gpio,i2c,spi,dialout,video")
        );
    }
}
