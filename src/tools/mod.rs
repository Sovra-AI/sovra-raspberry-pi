//! The tool list and what each tool promises. Read-only tools only look; the others
//! change the Pi and are marked so clients ask the person first.

pub mod buses;
pub mod gpio;
pub mod health;
pub mod pinout;
pub mod run;

use serde_json::{Map, Value, json};

use crate::bound;
use crate::system::System;

/// A tool's name, words and promises. `schema` lists every argument it accepts.
#[derive(Debug, Clone, Copy)]
#[expect(
    clippy::struct_excessive_bools,
    reason = "these are the four independent MCP tool annotations"
)]
pub struct Spec {
    pub name: &'static str,
    pub title: &'static str,
    pub description: &'static str,
    pub read_only: bool,
    /// May undo or interrupt something: drives a pin, restarts, runs arbitrary commands.
    pub destructive: bool,
    pub idempotent: bool,
    /// Reaches past the Pi itself (a command or test that may use the network).
    pub open_world: bool,
    pub schema: fn() -> Value,
}

/// A finished tool: a short plain-English summary and the structured facts behind it.
#[derive(Debug, Clone, PartialEq)]
pub struct Done {
    pub summary: String,
    pub data: Value,
}

impl Done {
    pub fn new(summary: impl Into<String>, data: Value) -> Self {
        Self {
            summary: summary.into(),
            data,
        }
    }
}

/// A tool that could not do its job, explained in words a person can act on.
#[derive(Debug, Clone, PartialEq)]
pub struct Failed {
    pub message: String,
    pub data: Value,
}

impl Failed {
    pub fn new(message: impl Into<String>) -> Self {
        Self {
            message: message.into(),
            data: Value::Null,
        }
    }

    #[must_use]
    pub fn with(mut self, data: Value) -> Self {
        self.data = data;
        self
    }
}

impl From<crate::system::HwError> for Failed {
    fn from(error: crate::system::HwError) -> Self {
        Self::new(error.to_string())
    }
}

pub type Outcome = Result<Done, Failed>;

fn no_args() -> Value {
    json!({"type": "object", "properties": {}, "additionalProperties": false})
}

macro_rules! schema {
    ($($body:tt)+) => {{
        fn schema() -> Value {
            json!($($body)+)
        }
        schema
    }};
}

pub const TOOLS: &[Spec] = &[
    Spec {
        name: "health",
        title: "Check the Pi's health",
        description: "Read the Pi's model, uptime, temperature, power and throttling flags, memory, free disk space, load and network addresses. Changes nothing.",
        read_only: true,
        destructive: false,
        idempotent: true,
        open_world: false,
        schema: no_args,
    },
    Spec {
        name: "services",
        title: "List background services",
        description: "List systemd services that have failed and the ones running now. Changes nothing.",
        read_only: true,
        destructive: false,
        idempotent: true,
        open_world: false,
        schema: no_args,
    },
    Spec {
        name: "logs",
        title: "Read recent logs",
        description: "Read the newest lines of the system log, optionally for one service (for example ssh.service) or only errors. At most 200 lines. Changes nothing.",
        read_only: true,
        destructive: false,
        idempotent: true,
        open_world: false,
        schema: schema!({
            "type": "object",
            "properties": {
                "unit": {"type": "string", "description": "A systemd unit such as ssh.service. Leave out for the whole system."},
                "lines": {"type": "integer", "minimum": 1, "maximum": 200, "default": 50},
                "errors_only": {"type": "boolean", "default": false, "description": "Only warnings and errors."},
                "user": {"type": "boolean", "default": false, "description": "The account's own (systemctl --user) services."}
            },
            "additionalProperties": false
        }),
    },
    Spec {
        name: "gpio_info",
        title: "List GPIO chips and lines",
        description: "List the GPIO chips and each line's name, direction and whether something is using it. Changes nothing.",
        read_only: true,
        destructive: false,
        idempotent: true,
        open_world: false,
        schema: no_args,
    },
    Spec {
        name: "gpio_read",
        title: "Read a GPIO pin",
        description: "Read whether a GPIO pin is high or low without changing its direction. Use the code number (GPIO 17 is physical pin 11 on the 40-pin header).",
        read_only: true,
        destructive: false,
        idempotent: true,
        open_world: false,
        schema: schema!({
            "type": "object",
            "properties": {
                "gpio": {"type": "integer", "minimum": 0, "maximum": 63, "description": "The GPIO code number, such as 17."},
                "chip": {"type": "string", "description": "Optional chip such as gpiochip0; found automatically when left out."}
            },
            "required": ["gpio"],
            "additionalProperties": false
        }),
    },
    Spec {
        name: "i2c_scan",
        title: "Find I2C devices",
        description: "Look for sensors and displays on an I2C bus (bus 1 is pins 3 and 5) at addresses 0x03 to 0x77, the way i2cdetect does, and name common ones.",
        read_only: true,
        destructive: false,
        idempotent: true,
        open_world: false,
        schema: schema!({
            "type": "object",
            "properties": {
                "bus": {"type": "integer", "minimum": 0, "maximum": 30, "default": 1}
            },
            "additionalProperties": false
        }),
    },
    Spec {
        name: "camera_check",
        title: "Check the camera",
        description: "List connected cameras with rpicam-hello (or libcamera-hello on older systems). Takes no picture.",
        read_only: true,
        destructive: false,
        idempotent: true,
        open_world: false,
        schema: no_args,
    },
    Spec {
        name: "pinout",
        title: "Show a board's pins",
        description: "Show a Raspberry Pi or Pico pin map: each physical pin's job, code number and usual bus. Takes a board id or everyday words such as \"pi 4\" or \"pico w\"; leave it out for this Pi. Set svg to get a drawing.",
        read_only: true,
        destructive: false,
        idempotent: true,
        open_world: false,
        schema: schema!({
            "type": "object",
            "properties": {
                "board": {"type": "string", "description": "A board id such as pi-5, or words such as \"zero 2\"."},
                "map": {"type": "string", "enum": ["j8", "p1-rev1", "p1-rev2", "p5", "pico"], "description": "One connector, when a board has several."},
                "svg": {"type": "boolean", "default": false, "description": "Return the drawing as SVG text."}
            },
            "additionalProperties": false
        }),
    },
    Spec {
        name: "self_test",
        title: "Test the whole Pi",
        description: "Check health, power history, temperature, disk, network, GPIO chips, whether I2C, SPI and the serial port are switched on, the camera and failed services. Each check passes, warns or fails, with a fix in plain words. Changes nothing.",
        read_only: true,
        destructive: false,
        idempotent: true,
        open_world: false,
        schema: no_args,
    },
    Spec {
        name: "gpio_write",
        title: "Switch a GPIO pin on or off",
        description: "Drive a GPIO pin high (3.3 V) or low for a short time, then release it back to an input. At most 10 seconds. Refuses pins that an enabled bus is using unless force is set.",
        read_only: false,
        destructive: true,
        idempotent: false,
        open_world: false,
        schema: schema!({
            "type": "object",
            "properties": {
                "gpio": {"type": "integer", "minimum": 0, "maximum": 63},
                "value": {"type": "boolean", "description": "true for high (3.3 V), false for low."},
                "duration_ms": {"type": "integer", "minimum": 1, "maximum": 10000, "default": 1000},
                "chip": {"type": "string"},
                "force": {"type": "boolean", "default": false, "description": "Use a pin that an enabled I2C, SPI or serial port normally owns."}
            },
            "required": ["gpio", "value"],
            "additionalProperties": false
        }),
    },
    Spec {
        name: "uart_loopback",
        title: "Test the serial port",
        description: "Send a short message out of the serial port and check it comes back. Needs a jumper wire from TX (pin 8) to RX (pin 10).",
        read_only: false,
        destructive: false,
        idempotent: true,
        open_world: false,
        schema: schema!({
            "type": "object",
            "properties": {
                "device": {"type": "string", "default": "/dev/serial0"}
            },
            "additionalProperties": false
        }),
    },
    Spec {
        name: "spi_loopback",
        title: "Test the SPI bus",
        description: "Send bytes over SPI and check they come back. Needs a jumper wire from MOSI (pin 19) to MISO (pin 21).",
        read_only: false,
        destructive: false,
        idempotent: true,
        open_world: false,
        schema: schema!({
            "type": "object",
            "properties": {
                "device": {"type": "string", "default": "/dev/spidev0.0"}
            },
            "additionalProperties": false
        }),
    },
    Spec {
        name: "run_tests",
        title: "Run a project's tests",
        description: "Run the tests of a project in ~/sovra-projects/<name>. Finds pytest, npm test, cargo test or make test by itself, or runs a given command. Bounded time and output.",
        read_only: false,
        destructive: false,
        idempotent: false,
        open_world: true,
        schema: schema!({
            "type": "object",
            "properties": {
                "project": {"type": "string", "description": "The folder name under ~/sovra-projects."},
                "command": {"type": "string", "description": "Optional test command, run with sh in the project folder."},
                "timeout_seconds": {"type": "integer", "minimum": 1, "maximum": 900, "default": 300}
            },
            "required": ["project"],
            "additionalProperties": false
        }),
    },
    Spec {
        name: "run_command",
        title: "Run a command on the Pi",
        description: "Run one shell command as this account, with a time limit and bounded output. Use for anything the other tools don't cover.",
        read_only: false,
        destructive: true,
        idempotent: false,
        open_world: true,
        schema: schema!({
            "type": "object",
            "properties": {
                "command": {"type": "string"},
                "cwd": {"type": "string", "description": "A folder inside the home folder; the home folder when left out."},
                "timeout_seconds": {"type": "integer", "minimum": 1, "maximum": 600, "default": 60}
            },
            "required": ["command"],
            "additionalProperties": false
        }),
    },
    Spec {
        name: "restart_service",
        title: "Restart a service",
        description: "Restart one systemd service (using sudo without a password for system services) and report whether it came back.",
        read_only: false,
        destructive: true,
        idempotent: false,
        open_world: false,
        schema: schema!({
            "type": "object",
            "properties": {
                "unit": {"type": "string"},
                "user": {"type": "boolean", "default": false, "description": "One of the account's own (systemctl --user) services."}
            },
            "required": ["unit"],
            "additionalProperties": false
        }),
    },
    Spec {
        name: "reboot",
        title: "Restart the Pi",
        description: "Restart the whole Pi a few seconds from now. Anything running stops; it is usually back within two minutes.",
        read_only: false,
        destructive: true,
        idempotent: false,
        open_world: false,
        schema: no_args,
    },
];

pub fn spec(name: &str) -> Option<&'static Spec> {
    TOOLS.iter().find(|spec| spec.name == name)
}

/// Runs one tool. Arguments outside the tool's schema are refused, so a typo is
/// reported instead of silently ignored.
pub fn call(system: &dyn System, name: &str, args: &Value) -> Outcome {
    let Some(spec) = spec(name) else {
        return Err(Failed::new(format!(
            "There is no tool called {name}. Tools: {}.",
            TOOLS
                .iter()
                .map(|spec| spec.name)
                .collect::<Vec<_>>()
                .join(", ")
        )));
    };
    let empty = Map::new();
    let args = match args {
        Value::Object(map) => map,
        Value::Null => &empty,
        _ => return Err(Failed::new("Tool arguments must be a JSON object.")),
    };
    let schema = (spec.schema)();
    if let Some(properties) = schema["properties"].as_object()
        && let Some(unknown) = args.keys().find(|key| !properties.contains_key(*key))
    {
        return Err(Failed::new(format!(
            "{name} has no setting called {unknown}. It accepts: {}.",
            if properties.is_empty() {
                "nothing".to_owned()
            } else {
                properties.keys().cloned().collect::<Vec<_>>().join(", ")
            }
        )));
    }
    let args = Args(args);
    match name {
        "health" => health::health(system),
        "services" => health::services(system),
        "logs" => health::logs(system, &args),
        "self_test" => health::self_test(system),
        "gpio_info" => gpio::info(system),
        "gpio_read" => gpio::read(system, &args),
        "gpio_write" => gpio::write(system, &args),
        "i2c_scan" => buses::i2c_scan(system, &args),
        "camera_check" => buses::camera(system),
        "uart_loopback" => buses::uart_loopback(system, &args),
        "spi_loopback" => buses::spi_loopback(system, &args),
        "pinout" => pinout::pinout(system, &args),
        "run_tests" => run::tests(system, &args),
        "run_command" => run::command(system, &args),
        "restart_service" => run::restart_service(system, &args),
        "reboot" => run::reboot(system),
        _ => Err(Failed::new(format!("{name} is listed but not wired up."))),
    }
}

/// The JSON every caller sees, at most [`bound::MAX_RESULT_BYTES`] long.
pub fn envelope(name: &str, outcome: &Outcome) -> Value {
    let value = match outcome {
        Ok(done) => json!({"tool": name, "ok": true, "summary": done.summary, "data": done.data}),
        Err(failed) => {
            json!({"tool": name, "ok": false, "summary": failed.message, "data": failed.data})
        }
    };
    bound::fit(value)
}

/// Typed access to a tool's arguments.
pub struct Args<'a>(&'a Map<String, Value>);

impl Args<'_> {
    pub fn text(&self, key: &str) -> Result<Option<&str>, Failed> {
        match self.0.get(key) {
            None | Some(Value::Null) => Ok(None),
            Some(Value::String(text)) => Ok(Some(text.as_str())),
            Some(_) => Err(Failed::new(format!("{key} must be text."))),
        }
    }

    pub fn flag(&self, key: &str) -> Result<bool, Failed> {
        match self.0.get(key) {
            None | Some(Value::Null) => Ok(false),
            Some(Value::Bool(flag)) => Ok(*flag),
            Some(_) => Err(Failed::new(format!("{key} must be true or false."))),
        }
    }

    pub fn required_flag(&self, key: &str) -> Result<bool, Failed> {
        match self.0.get(key) {
            Some(Value::Bool(flag)) => Ok(*flag),
            None | Some(Value::Null) => Err(Failed::new(format!("{key} is needed."))),
            Some(_) => Err(Failed::new(format!("{key} must be true or false."))),
        }
    }

    pub fn number(&self, key: &str, default: u64, max: u64) -> Result<u64, Failed> {
        match self.0.get(key) {
            None | Some(Value::Null) => Ok(default),
            Some(value) => value
                .as_u64()
                .filter(|number| *number <= max)
                .ok_or_else(|| {
                    Failed::new(format!("{key} must be a whole number from 0 to {max}."))
                }),
        }
    }

    pub fn required_number(&self, key: &str, max: u64) -> Result<u64, Failed> {
        if self.0.get(key).is_none_or(Value::is_null) {
            return Err(Failed::new(format!("{key} is needed.")));
        }
        self.number(key, 0, max)
    }
}

/// Turns `sovra-pi call` arguments into a tool's JSON arguments: nothing, one JSON
/// object, or `key=value` pairs whose values are JSON when they parse (`17`, `true`) and
/// text otherwise. Pairs are easier to quote through `ssh` than JSON.
pub fn args_from_cli(args: &[String]) -> Result<Value, String> {
    if let [only] = args
        && only.trim_start().starts_with('{')
    {
        return serde_json::from_str(only)
            .map_err(|error| format!("The arguments aren't valid JSON: {error}"));
    }
    let mut map = Map::new();
    for arg in args {
        let (key, value) = arg
            .split_once('=')
            .ok_or_else(|| format!("\"{arg}\" should look like key=value, for example gpio=17."))?;
        let value = serde_json::from_str::<Value>(value)
            .ok()
            .filter(|value| !value.is_object() && !value.is_array())
            .unwrap_or_else(|| Value::String(value.to_owned()));
        map.insert(key.to_owned(), value);
    }
    Ok(Value::Object(map))
}

/// A systemd unit name: letters, digits and `@._:-`, never starting with `-`.
pub fn valid_unit(unit: &str) -> bool {
    !unit.is_empty()
        && unit.len() <= 256
        && !unit.starts_with('-')
        && unit
            .bytes()
            .all(|byte| byte.is_ascii_alphanumeric() || b"@._:-\\".contains(&byte))
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::fake::Fake;

    #[test]
    fn every_tool_has_words_a_schema_and_honest_annotations() {
        let mut names = std::collections::BTreeSet::new();
        for spec in TOOLS {
            assert!(names.insert(spec.name), "{}", spec.name);
            assert!(!spec.title.is_empty() && spec.title.len() <= 120);
            assert!(spec.description.len() > 30 && spec.description.len() <= 1000);
            let schema = (spec.schema)();
            assert_eq!(schema["type"], "object", "{}", spec.name);
            assert_eq!(schema["additionalProperties"], false, "{}", spec.name);
            assert!(!(spec.read_only && spec.destructive), "{}", spec.name);
        }
        let read_only: Vec<_> = TOOLS
            .iter()
            .filter(|spec| spec.read_only)
            .map(|spec| spec.name)
            .collect();
        assert_eq!(
            read_only,
            [
                "health",
                "services",
                "logs",
                "gpio_info",
                "gpio_read",
                "i2c_scan",
                "camera_check",
                "pinout",
                "self_test"
            ]
        );
        let destructive: Vec<_> = TOOLS
            .iter()
            .filter(|spec| spec.destructive)
            .map(|spec| spec.name)
            .collect();
        assert_eq!(
            destructive,
            ["gpio_write", "run_command", "restart_service", "reboot"]
        );
        for name in ["uart_loopback", "spi_loopback"] {
            let spec = spec(name).expect("tool");
            assert!(!spec.read_only);
            assert!(spec.description.contains("jumper"), "{name}");
        }
    }

    #[test]
    fn unknown_tools_and_settings_are_refused_in_words() {
        let fake = Fake::default();
        let error = call(&fake, "format_disk", &json!({})).expect_err("no such tool");
        assert!(error.message.contains("no tool called format_disk"));
        let error = call(&fake, "health", &json!({"verbose": true})).expect_err("no setting");
        assert!(error.message.contains("no setting called verbose"));
        assert!(error.message.contains("nothing"));
        let error = call(&fake, "health", &json!([1])).expect_err("not an object");
        assert!(error.message.contains("JSON object"));
        let error = call(&fake, "logs", &json!({"lines": "many"})).expect_err("not a number");
        assert!(error.message.contains("whole number"));
        let error = call(&fake, "logs", &json!({"lines": 5000})).expect_err("too many");
        assert!(error.message.contains("200"));
    }

    #[test]
    fn envelopes_are_bounded() {
        let big = Done::new("big", json!({"output": "x".repeat(100_000)}));
        let value = envelope("run_command", &Ok(big));
        assert!(value.to_string().len() <= bound::MAX_RESULT_BYTES);
        assert_eq!(value["ok"], true);
        assert_eq!(value["truncated"], true);
    }

    #[test]
    fn terminal_arguments_become_json() {
        let args = |list: &[&str]| {
            args_from_cli(&list.iter().map(|arg| (*arg).to_owned()).collect::<Vec<_>>())
        };
        assert_eq!(args(&[]), Ok(json!({})));
        assert_eq!(args(&[r#"{"gpio": 17}"#]), Ok(json!({"gpio": 17})));
        assert_eq!(
            args(&[
                "gpio=17",
                "value=true",
                "unit=ssh.service",
                "command=ls -la"
            ]),
            Ok(json!({"gpio": 17, "value": true, "unit": "ssh.service", "command": "ls -la"}))
        );
        assert_eq!(args(&["board=\"pi 4\""]), Ok(json!({"board": "pi 4"})));
        assert!(args(&["gpio"]).is_err());
        assert!(args(&["{nope"]).is_err());
    }

    #[test]
    fn unit_names_cannot_become_options_or_commands() {
        assert!(valid_unit("ssh.service"));
        assert!(valid_unit("getty@tty1.service"));
        assert!(valid_unit("my-app"));
        for bad in [
            "",
            "-x",
            "a b",
            "a;reboot",
            "$(id)",
            "a/b",
            &"a".repeat(300),
        ] {
            assert!(!valid_unit(bad), "{bad}");
        }
    }
}
