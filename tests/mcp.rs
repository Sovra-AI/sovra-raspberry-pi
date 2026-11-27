//! Drives `sovra-pi serve` the way Sovra or any MCP client does: newline-delimited
//! JSON-RPC on stdin and stdout.

use std::io::{BufRead as _, BufReader, Write as _};
use std::process::{Child, ChildStdin, Command, Stdio};
use std::sync::mpsc::{Receiver, channel};
use std::time::Duration;

use serde_json::{Value, json};

struct Server {
    child: Child,
    stdin: ChildStdin,
    lines: Receiver<String>,
}

impl Server {
    fn start() -> Self {
        let mut child = Command::new(env!("CARGO_BIN_EXE_sovra-pi"))
            .arg("serve")
            .stdin(Stdio::piped())
            .stdout(Stdio::piped())
            .stderr(Stdio::null())
            .spawn()
            .expect("sovra-pi starts");
        let stdin = child.stdin.take().expect("stdin");
        let stdout = child.stdout.take().expect("stdout");
        let (send, lines) = channel();
        std::thread::spawn(move || {
            for line in BufReader::new(stdout).lines().map_while(Result::ok) {
                if send.send(line).is_err() {
                    break;
                }
            }
        });
        Self {
            child,
            stdin,
            lines,
        }
    }

    fn send(&mut self, message: &Value) {
        writeln!(self.stdin, "{message}").expect("write");
        self.stdin.flush().expect("flush");
    }

    fn request(&mut self, id: u64, method: &str, params: &Value) -> Value {
        self.send(&json!({"jsonrpc": "2.0", "id": id, "method": method, "params": params}));
        loop {
            let line = self
                .lines
                .recv_timeout(Duration::from_secs(20))
                .expect("the server answers in time");
            let message: Value = serde_json::from_str(&line).expect("JSON-RPC line");
            if message["id"] == id {
                return message;
            }
        }
    }
}

impl Drop for Server {
    fn drop(&mut self) {
        let _ = self.child.kill();
        let _ = self.child.wait();
    }
}

#[test]
fn an_mcp_client_lists_annotated_tools_and_calls_one() {
    let mut server = Server::start();
    let init = server.request(
        1,
        "initialize",
        &json!({
            "protocolVersion": "2025-06-18",
            "capabilities": {},
            "clientInfo": {"name": "test", "version": "1"}
        }),
    );
    assert_eq!(init["result"]["serverInfo"]["name"], "sovra-pi");
    assert!(init["result"]["capabilities"]["tools"].is_object());
    server.send(&json!({"jsonrpc": "2.0", "method": "notifications/initialized"}));

    let list = server.request(2, "tools/list", &json!({}));
    let tools = list["result"]["tools"].as_array().expect("tools");
    let annotation = |name: &str, hint: &str| {
        tools
            .iter()
            .find(|tool| tool["name"] == name)
            .unwrap_or_else(|| panic!("{name} is listed"))["annotations"][hint]
            .clone()
    };
    assert_eq!(tools.len(), 16);
    for name in [
        "health",
        "services",
        "logs",
        "gpio_info",
        "gpio_read",
        "i2c_scan",
        "camera_check",
        "pinout",
        "self_test",
    ] {
        assert_eq!(annotation(name, "readOnlyHint"), true, "{name}");
    }
    for name in ["gpio_write", "run_command", "restart_service", "reboot"] {
        assert_eq!(annotation(name, "readOnlyHint"), false, "{name}");
        assert_eq!(annotation(name, "destructiveHint"), true, "{name}");
    }
    for name in ["uart_loopback", "spi_loopback", "run_tests"] {
        assert_eq!(annotation(name, "readOnlyHint"), false, "{name}");
        assert_eq!(annotation(name, "destructiveHint"), false, "{name}");
    }

    let call = server.request(
        3,
        "tools/call",
        &json!({"name": "pinout", "arguments": {"board": "pi 4", "svg": true}}),
    );
    assert_eq!(call["result"]["isError"], false);
    let text = call["result"]["content"][0]["text"].as_str().expect("text");
    assert!(text.len() <= 16 * 1024);
    let envelope: Value = serde_json::from_str(text).expect("envelope");
    assert_eq!(envelope["ok"], true);
    assert!(
        envelope["summary"]
            .as_str()
            .expect("summary")
            .contains("Raspberry Pi 4 Model B")
    );
    assert!(
        envelope["data"]["svg"]
            .as_str()
            .expect("svg")
            .starts_with("<svg")
    );

    let refused = server.request(
        4,
        "tools/call",
        &json!({"name": "pinout", "arguments": {"colour": "red"}}),
    );
    assert_eq!(refused["result"]["isError"], true);
}

#[test]
fn the_terminal_call_prints_the_same_envelope() {
    let output = Command::new(env!("CARGO_BIN_EXE_sovra-pi"))
        .args(["call", "pinout", "board=zero 2"])
        .output()
        .expect("runs");
    assert!(output.status.success());
    let envelope: Value = serde_json::from_slice(&output.stdout).expect("JSON");
    assert_eq!(envelope["data"]["board"]["id"], "zero-2-w");

    let output = Command::new(env!("CARGO_BIN_EXE_sovra-pi"))
        .args(["call", "no_such_tool"])
        .output()
        .expect("runs");
    assert!(!output.status.success());

    let output = Command::new(env!("CARGO_BIN_EXE_sovra-pi"))
        .args(["pinout", "pico", "w", "--svg"])
        .output()
        .expect("runs");
    assert!(output.status.success());
    assert!(String::from_utf8_lossy(&output.stdout).contains("Raspberry Pi Pico W"));
}
