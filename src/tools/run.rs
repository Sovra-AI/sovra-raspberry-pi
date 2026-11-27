//! Tools that run things: project tests, one bounded command, a service restart and a
//! reboot. Every one changes the Pi, so clients ask the person before calling them.

use std::io;
use std::path::{Component, Path, PathBuf};
use std::time::{Duration, Instant};

use serde_json::json;

use super::{Args, Done, Failed, Outcome, valid_unit};
use crate::bound;
use crate::system::{Cmd, Output, System};

/// Projects live in `~/sovra-projects/<name>`.
pub const PROJECTS: &str = "sovra-projects";

fn home(system: &dyn System) -> Result<PathBuf, Failed> {
    system
        .home()
        .ok_or_else(|| Failed::new("This account has no home folder."))
}

/// A folder name: letters, digits, `.`, `_` and `-`, never hidden or a path.
fn valid_project(name: &str) -> bool {
    !name.is_empty()
        && name.len() <= 64
        && !name.starts_with(['.', '-'])
        && name
            .bytes()
            .all(|byte| byte.is_ascii_alphanumeric() || b"._-".contains(&byte))
}

fn project_dir(system: &dyn System, name: &str) -> Result<PathBuf, Failed> {
    if !valid_project(name) {
        return Err(Failed::new(format!(
            "\"{name}\" isn't a project folder name. Use the folder's name inside ~/{PROJECTS}, such as weather-station."
        )));
    }
    let projects = home(system)?.join(PROJECTS);
    let dir = projects.join(name);
    if system.is_dir(&dir) {
        return Ok(dir);
    }
    let known = system
        .list(&projects.to_string_lossy())
        .unwrap_or_default()
        .into_iter()
        .filter(|entry| system.is_dir(&projects.join(entry)))
        .collect::<Vec<_>>();
    Err(Failed::new(if known.is_empty() {
        format!("There is no project called {name}: ~/{PROJECTS} has no projects yet.")
    } else {
        format!(
            "There is no project called {name} in ~/{PROJECTS}. Projects there: {}.",
            known.join(", ")
        )
    }))
}

/// How a project's tests are run.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct Runner {
    pub name: &'static str,
    pub program: &'static str,
    pub args: &'static [&'static str],
    /// What to install when the program is missing.
    pub install: &'static str,
}

const PYTEST: Runner = Runner {
    name: "pytest",
    program: "python3",
    args: &["-m", "pytest", "-q", "--color=no"],
    install: "sudo apt install -y python3-pytest",
};
const NPM: Runner = Runner {
    name: "npm test",
    program: "npm",
    args: &["test", "--silent"],
    install: "sudo apt install -y nodejs npm",
};
const CARGO: Runner = Runner {
    name: "cargo test",
    program: "cargo",
    args: &["test", "--color=never"],
    install: "Rust from https://rustup.rs",
};
const MAKE: Runner = Runner {
    name: "make test",
    program: "make",
    args: &["test"],
    install: "sudo apt install -y make",
};

/// Finds the test runner from the project's files: pytest, then npm, cargo and make.
pub fn detect(system: &dyn System, dir: &Path) -> Option<Runner> {
    let has = |file: &str| system.exists(&dir.join(file).to_string_lossy());
    let read = |file: &str| system.read(&dir.join(file).to_string_lossy()).ok();
    let python_tests = ["pytest.ini", "conftest.py", "tox.ini", "tests", "test"]
        .iter()
        .any(|file| has(file))
        || read("pyproject.toml").is_some_and(|text| text.contains("pytest"))
        || read("setup.cfg").is_some_and(|text| text.contains("pytest"))
        || system
            .list(&dir.to_string_lossy())
            .unwrap_or_default()
            .iter()
            .any(|file| {
                Path::new(file)
                    .extension()
                    .is_some_and(|extension| extension == "py")
                    && (file.starts_with("test_") || file.ends_with("_test.py"))
            });
    // A Node or Rust project's own tests folder means those tests, not Python's.
    let node_tests = read("package.json").is_some_and(|text| {
        serde_json::from_str::<serde_json::Value>(&text).is_ok_and(|package| {
            package["scripts"]["test"]
                .as_str()
                .is_some_and(|script| !script.contains("no test specified"))
        })
    });
    if node_tests {
        return Some(NPM);
    }
    if has("Cargo.toml") {
        return Some(CARGO);
    }
    if python_tests {
        return Some(PYTEST);
    }
    let make_tests = ["Makefile", "makefile", "GNUmakefile"].iter().any(|file| {
        read(file).is_some_and(|text| text.lines().any(|line| line.starts_with("test:")))
    });
    make_tests.then_some(MAKE)
}

/// stdout and stderr as one readable text, newest output kept.
fn combined(output: &Output) -> (String, bool) {
    let mut text = bound::clean(&output.stdout);
    let errors = bound::clean(&output.stderr);
    if !errors.trim().is_empty() {
        if !text.is_empty() && !text.ends_with('\n') {
            text.push('\n');
        }
        text.push_str(&errors);
    }
    let (text, cut) = bound::tail(text.trim_end(), bound::TEXT_TAIL);
    (text, cut || output.cut)
}

fn last_line(text: &str) -> &str {
    text.lines()
        .rev()
        .map(str::trim)
        .find(|line| !line.is_empty())
        .unwrap_or("")
}

fn missing(program: &str, install: &str) -> Failed {
    Failed::new(format!(
        "{program} isn't installed on the Pi. Install it with: {install}"
    ))
}

pub fn tests(system: &dyn System, args: &Args<'_>) -> Outcome {
    let project = args.text("project")?.unwrap_or_default();
    let dir = project_dir(system, project)?;
    let timeout = args.number("timeout_seconds", 300, 900)?.max(1);
    let custom = args
        .text("command")?
        .map(str::trim)
        .filter(|text| !text.is_empty());
    let (name, cmd, install) = if let Some(command) = custom {
        if command.len() > 4096 {
            return Err(Failed::new("The test command is too long."));
        }
        ("your command", Cmd::new("sh", &["-c", command]), "")
    } else {
        let runner = detect(system, &dir).ok_or_else(|| {
            Failed::new(format!(
                "I couldn't tell how to test {project}: it has no pytest tests, npm test script, Cargo.toml or Makefile test target. Say which command runs its tests."
            ))
        })?;
        let mut cmd = Cmd::new(runner.program, runner.args);
        // Raspberry Pi OS keeps pip out of the system Python, so projects use a venv.
        let venv = dir.join(".venv/bin/python");
        if runner == PYTEST && system.exists(&venv.to_string_lossy()) {
            cmd.program = venv.to_string_lossy().into_owned();
        }
        (runner.name, cmd, runner.install)
    };
    let cmd = cmd.cwd(dir.clone()).timeout(Duration::from_secs(timeout));
    let started = Instant::now();
    let output = system.run(&cmd).map_err(|error| {
        if error.kind() == io::ErrorKind::NotFound {
            missing(
                &cmd.program,
                if install.is_empty() {
                    "sudo apt install"
                } else {
                    install
                },
            )
        } else {
            Failed::new(format!("The tests couldn't start: {error}"))
        }
    })?;
    let seconds = started.elapsed().as_secs_f64();
    let (text, cut) = combined(&output);
    let data = json!({
        "project": project,
        "runner": name,
        "command": cmd.key(),
        "passed": output.success(),
        "exit_code": output.code,
        "timed_out": output.timed_out,
        "seconds": (seconds * 10.0).round() / 10.0,
        "output": text,
        "cut": cut,
    });
    let result = last_line(&text);
    if output.success() {
        Ok(Done::new(
            format!("All tests passed in {project} ({name}). {result}")
                .trim_end()
                .to_owned(),
            data,
        ))
    } else if output.timed_out {
        Err(Failed::new(format!(
            "The tests in {project} were stopped after {timeout} seconds. Something may be waiting for hardware or input."
        ))
        .with(data))
    } else {
        Err(Failed::new(format!("Tests failed in {project} ({name}): {result}")).with(data))
    }
}

/// A folder inside home: relative to it, or absolute under it, never with `..`.
fn inside_home(home: &Path, folder: &str) -> Option<PathBuf> {
    let path = Path::new(folder);
    let path = if path.is_absolute() {
        path.strip_prefix(home).ok()?.to_path_buf()
    } else {
        path.strip_prefix("~").unwrap_or(path).to_path_buf()
    };
    path.components()
        .all(|part| matches!(part, Component::Normal(_) | Component::CurDir))
        .then(|| home.join(path))
}

pub fn command(system: &dyn System, args: &Args<'_>) -> Outcome {
    let command = args
        .text("command")?
        .map(str::trim)
        .filter(|text| !text.is_empty())
        .ok_or_else(|| Failed::new("command is needed."))?;
    if command.len() > 4096 {
        return Err(Failed::new(
            "The command is too long (at most 4096 characters).",
        ));
    }
    let home = home(system)?;
    let cwd = match args.text("cwd")? {
        None => home.clone(),
        Some(folder) => inside_home(&home, folder)
            .filter(|dir| system.is_dir(dir))
            .ok_or_else(|| {
                Failed::new(format!("{folder} isn't a folder inside the home folder."))
            })?,
    };
    let timeout = args.number("timeout_seconds", 60, 600)?.max(1);
    let cmd = Cmd::new("sh", &["-c", command])
        .cwd(cwd.clone())
        .timeout(Duration::from_secs(timeout));
    let output = system
        .run(&cmd)
        .map_err(|error| Failed::new(format!("The command couldn't start: {error}")))?;
    let (stdout, out_cut) = bound::tail(bound::clean(&output.stdout).trim_end(), bound::TEXT_TAIL);
    let (stderr, err_cut) = bound::tail(bound::clean(&output.stderr).trim_end(), 4 * 1024);
    let data = json!({
        "command": command,
        "cwd": cwd,
        "exit_code": output.code,
        "timed_out": output.timed_out,
        "stdout": stdout,
        "stderr": stderr,
        "cut": out_cut || err_cut || output.cut,
    });
    if output.success() {
        let lines = stdout.lines().count();
        Ok(Done::new(
            match lines {
                0 => "The command finished and printed nothing.".to_owned(),
                1 => format!("The command finished: {}", last_line(&stdout)),
                _ => format!("The command finished and printed {lines} lines."),
            },
            data,
        ))
    } else if output.timed_out {
        Err(Failed::new(format!("The command was stopped after {timeout} seconds.")).with(data))
    } else {
        let reason = last_line(if stderr.trim().is_empty() {
            &stdout
        } else {
            &stderr
        });
        Err(Failed::new(format!(
            "The command failed (exit code {}): {reason}",
            output
                .code
                .map_or_else(|| "none".to_owned(), |code| code.to_string())
        ))
        .with(data))
    }
}

fn sudo_problem(output: &Output) -> Option<&'static str> {
    (output.stderr.contains("password is required") || output.stderr.contains("a terminal is required"))
        .then_some("This account needs a password for sudo, so I can't do this without one. Give it passwordless sudo, or use a service of your own with user set.")
}

pub fn restart_service(system: &dyn System, args: &Args<'_>) -> Outcome {
    let unit = args
        .text("unit")?
        .ok_or_else(|| Failed::new("unit is needed, such as ssh.service."))?;
    if !valid_unit(unit) {
        return Err(Failed::new(format!(
            "\"{unit}\" isn't a service name. Use a name such as ssh.service."
        )));
    }
    let user = args.flag("user")?;
    let restart = if user {
        Cmd::new("systemctl", &["--user", "restart", unit])
    } else {
        Cmd::new("sudo", &["-n", "systemctl", "restart", unit])
    }
    .timeout(Duration::from_secs(90));
    let output = system
        .run(&restart)
        .map_err(|_| Failed::new("systemctl or sudo was not found on this system."))?;
    if !output.success() {
        if let Some(problem) = sudo_problem(&output) {
            return Err(Failed::new(problem));
        }
        let reason = last_line(&output.stderr);
        return Err(Failed::new(if reason.contains("not found") {
            format!("There is no service called {unit}.")
        } else {
            format!("{unit} couldn't be restarted: {reason}")
        }));
    }
    let mut check = vec!["is-active", unit];
    if user {
        check.insert(0, "--user");
    }
    let state = system
        .run(&Cmd::new("systemctl", &check).timeout(Duration::from_secs(10)))
        .map(|output| output.stdout.trim().to_owned())
        .unwrap_or_default();
    let data = json!({"unit": unit, "user": user, "state": state});
    if state == "active" {
        Ok(Done::new(
            format!("{unit} restarted and is running again."),
            data,
        ))
    } else {
        Err(Failed::new(format!(
            "{unit} restarted, but it is \"{state}\" now. Its logs say why (the logs tool with unit {unit})."
        ))
        .with(data))
    }
}

pub fn reboot(system: &dyn System) -> Outcome {
    // A timer a few seconds out lets this answer reach the client before the link drops.
    let cmd = Cmd::new(
        "sudo",
        &[
            "-n",
            "systemd-run",
            "--on-active=5",
            "--unit=sovra-pi-reboot",
            "systemctl",
            "reboot",
        ],
    )
    .timeout(Duration::from_secs(20));
    let output = system
        .run(&cmd)
        .map_err(|_| Failed::new("sudo or systemd-run was not found on this system."))?;
    if output.success() {
        Ok(Done::new(
            "The Pi restarts in about five seconds. Anything running stops; it is usually back within two minutes.",
            json!({"restarting_in_seconds": 5}),
        ))
    } else if let Some(problem) = sudo_problem(&output) {
        Err(Failed::new(problem))
    } else {
        Err(Failed::new(format!(
            "The restart couldn't be scheduled: {}",
            last_line(&output.stderr)
        )))
    }
}

#[cfg(test)]
mod tests {
    use std::path::PathBuf;

    use serde_json::json;

    use super::*;
    use crate::fake::Fake;
    use crate::tools::call;

    fn with_project(files: &[(&str, &str)]) -> Fake {
        let mut fake = Fake {
            home: Some(PathBuf::from("/home/ada")),
            dirs: vec![PathBuf::from("/home/ada/sovra-projects/weather")],
            ..Fake::default()
        };
        for (file, text) in files {
            fake = fake.file(&format!("/home/ada/sovra-projects/weather/{file}"), text);
        }
        fake
    }

    fn runner(files: &[(&str, &str)]) -> Option<&'static str> {
        let fake = with_project(files);
        detect(&fake, Path::new("/home/ada/sovra-projects/weather")).map(|runner| runner.name)
    }

    #[test]
    fn test_runners_are_found_from_the_project_files() {
        assert_eq!(
            runner(&[("test_sensor.py", "def test_x(): pass")]),
            Some("pytest")
        );
        assert_eq!(
            runner(&[("pyproject.toml", "[tool.pytest.ini_options]")]),
            Some("pytest")
        );
        assert_eq!(runner(&[("tests/test_a.py", "")]), Some("pytest"));
        assert_eq!(
            runner(&[("package.json", r#"{"scripts":{"test":"node --test"}}"#)]),
            Some("npm test")
        );
        assert_eq!(
            runner(&[(
                "package.json",
                r#"{"scripts":{"test":"echo \"Error: no test specified\" && exit 1"}}"#
            )]),
            None
        );
        assert_eq!(
            runner(&[("Cargo.toml", "[package]"), ("tests/a.rs", "")]),
            Some("cargo test")
        );
        assert_eq!(
            runner(&[("Makefile", "all:\n\ttrue\ntest:\n\t./run\n")]),
            Some("make test")
        );
        assert_eq!(runner(&[("Makefile", "all:\n")]), None);
        assert_eq!(runner(&[("main.py", "print(1)")]), None);
    }

    #[test]
    fn run_tests_reports_pass_fail_and_missing_projects() {
        let passing = with_project(&[("test_sensor.py", "")]).command(
            "python3 -m pytest -q --color=no",
            Output::ok("..\n2 passed in 0.03s\n"),
        );
        let done = call(&passing, "run_tests", &json!({"project": "weather"})).expect("pass");
        assert_eq!(
            done.summary,
            "All tests passed in weather (pytest). 2 passed in 0.03s"
        );

        let failing = with_project(&[("test_sensor.py", "")]).command(
            "python3 -m pytest -q --color=no",
            Output {
                code: Some(1),
                stdout: "F.\n1 failed, 1 passed in 0.05s\n".into(),
                ..Output::default()
            },
        );
        let error = call(&failing, "run_tests", &json!({"project": "weather"})).expect_err("fail");
        assert_eq!(
            error.message,
            "Tests failed in weather (pytest): 1 failed, 1 passed in 0.05s"
        );
        assert_eq!(error.data["exit_code"], 1);

        let missing = with_project(&[("test_sensor.py", "")]);
        let error = call(&missing, "run_tests", &json!({"project": "weather"})).expect_err("none");
        assert!(error.message.contains("python3-pytest"));

        let error = call(&passing, "run_tests", &json!({"project": "../etc"})).expect_err("path");
        assert!(error.message.contains("isn't a project folder name"));
        let error = call(&passing, "run_tests", &json!({"project": "garden"})).expect_err("absent");
        assert!(error.message.contains("no project called garden"));

        let venv = with_project(&[("test_sensor.py", ""), (".venv/bin/python", "")]).command(
            "/home/ada/sovra-projects/weather/.venv/bin/python -m pytest -q --color=no",
            Output::ok("1 passed in 0.01s\n"),
        );
        call(&venv, "run_tests", &json!({"project": "weather"})).expect("venv pytest");

        let custom = with_project(&[]).command("sh -c ./check.sh", Output::ok("ok\n"));
        call(
            &custom,
            "run_tests",
            &json!({"project": "weather", "command": "./check.sh"}),
        )
        .expect("custom command");
    }

    #[test]
    fn commands_stay_in_home_and_report_failures() {
        let fake = Fake {
            home: Some(PathBuf::from("/home/ada")),
            dirs: vec![PathBuf::from("/home/ada/code")],
            ..Fake::default()
        }
        .command("sh -c uname -a", Output::ok("Linux pi 6.6\n"))
        .command("sh -c false", Output::failed(1, "nope\n"));
        let done = call(&fake, "run_command", &json!({"command": "uname -a"})).expect("ran");
        assert_eq!(done.summary, "The command finished: Linux pi 6.6");
        let error = call(&fake, "run_command", &json!({"command": "false"})).expect_err("failed");
        assert!(error.message.contains("exit code 1"));
        assert!(
            call(
                &fake,
                "run_command",
                &json!({"command": "uname -a", "cwd": "code"})
            )
            .is_ok()
        );
        for bad in ["/etc", "../bob", "code/../../x"] {
            assert!(
                call(
                    &fake,
                    "run_command",
                    &json!({"command": "uname -a", "cwd": bad})
                )
                .is_err(),
                "{bad}"
            );
        }
        assert!(call(&fake, "run_command", &json!({"command": "  "})).is_err());
        assert_eq!(
            inside_home(Path::new("/home/ada"), "/home/ada/code"),
            Some(PathBuf::from("/home/ada/code"))
        );
    }

    #[test]
    fn restarts_and_reboots_use_sudo_without_a_prompt() {
        let fake = Fake::default()
            .command("sudo -n systemctl restart ssh.service", Output::ok(""))
            .command("systemctl is-active ssh.service", Output::ok("active\n"))
            .command(
                "sudo -n systemctl restart bad.service",
                Output::failed(1, "sudo: a password is required\n"),
            )
            .command(
                "sudo -n systemd-run --on-active=5 --unit=sovra-pi-reboot systemctl reboot",
                Output::ok("Running timer as unit: sovra-pi-reboot.timer\n"),
            );
        let done =
            call(&fake, "restart_service", &json!({"unit": "ssh.service"})).expect("restart");
        assert!(done.summary.contains("running again"));
        let error =
            call(&fake, "restart_service", &json!({"unit": "bad.service"})).expect_err("sudo");
        assert!(error.message.contains("password for sudo"));
        assert!(call(&fake, "restart_service", &json!({"unit": "a;reboot"})).is_err());
        let done = call(&fake, "reboot", &json!({})).expect("reboot");
        assert!(done.summary.contains("five seconds"));
    }
}
