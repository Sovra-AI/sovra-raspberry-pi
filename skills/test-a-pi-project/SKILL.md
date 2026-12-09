---
name: test-a-pi-project
description: Use when someone wants to copy a project (Python, Node, Rust or anything with a Makefile) to their Raspberry Pi, run its tests there, run it on the Pi, or find out why it fails on the Pi.
metadata:
  sovra-title: Test a project on my Raspberry Pi
  sovra-example: Copy my weather station project to the Raspberry Pi and check its tests pass there
---

# Test a project on a Raspberry Pi

Projects live on the Pi in `~/sovra-projects/NAME`, one folder each. This copies a project
onto a Pi computer, Pi Zero, keyboard computer or Compute Module over the network. It needs
that board set up with the "Set up my Raspberry Pi" skill. A Pico program is copied over
USB with "Set up my Pico" or "Build something for my Raspberry Pi".

## How to work

- Run every command yourself with the `run_terminal_command` tool; each one shows the
  person an approval card. Never paste commands into the chat for them to run.
- Find the Pi: run `grep -A3 '^# sovra-raspberry-pi' ~/.ssh/config`. The `Host` line after
  each match is a Pi's short name, PI below. With none, offer the setup skill and stop.
- NAME is the project's folder name: letters, numbers, `.`, `_` and `-` only (for example
  `weather-station`).

## 1. Copy the project to the Pi

Ask which folder on this computer holds the project if it isn't clear. Then copy it, leaving
out build output and installed packages, which are made again on the Pi:

```sh
ssh -o BatchMode=yes PI 'mkdir -p ~/sovra-projects/NAME' && rsync -a --delete --exclude .git --exclude node_modules --exclude target --exclude .venv --exclude __pycache__ -e 'ssh -o BatchMode=yes' FOLDER/ PI:sovra-projects/NAME/
```

`--delete` makes the Pi's copy match this computer's exactly, so files deleted here are
deleted there too. If `rsync` is missing on either side, use
`scp -o BatchMode=yes -r FOLDER/. PI:sovra-projects/NAME/` instead (it does not delete old
files).

## 2. Install what it needs, once

Look at the project's files and install only what they ask for, inside the project folder,
with `ssh -o BatchMode=yes PI 'cd ~/sovra-projects/NAME && …'`:

- **Python** (`requirements.txt` or `pyproject.toml`): Raspberry Pi OS keeps pip out of the
  system Python, so make a virtual environment in the project:
  `python3 -m venv --system-site-packages .venv && .venv/bin/pip install -r requirements.txt pytest`
  (or `.venv/bin/pip install -e . pytest`). `--system-site-packages` keeps the Pi's own GPIO
  libraries (`gpiozero`, `lgpio`, `picamera2`) available. The tests then run with this
  environment automatically.
- **Node** (`package.json`): `npm ci` (or `npm install` without a lock file). If `npm` is
  missing: `sudo apt install -y nodejs npm`.
- **Rust** (`Cargo.toml`): needs Rust on the Pi (<https://rustup.rs>); building is slow on
  small Pis.
- System packages (`sudo apt install -y …`) change the whole Pi: say which and why first.

Installing can take several minutes on a small Pi.

## 3. Run the tests

Run `ssh -o BatchMode=yes PI '~/.local/bin/sovra-pi call run_tests project=NAME'`.

It finds the tests by itself: pytest for Python (using `.venv` when there is one), then
`npm test`, `cargo test` or `make test`. To use another command, add
`command="…"` (run in the project folder), and `timeout_seconds=N` (default 300, up to 900)
for slow tests. The terminal waits at most 600 seconds, so keep `timeout_seconds` under
that.

It prints JSON: `ok` is true when everything passed; `summary` gives the result line (for
example `3 passed in 0.41s`); `data.output` is the end of the test output.

- **Passed:** say so in one sentence with the count.
- **Failed:** read `data.output`, find the first real failure, and explain it in plain
  words: what was expected, what happened, and the likely cause. Hardware-related failures
  on the Pi are often wiring, a switched-off bus (I2C, SPI, serial) or a missing account
  group; the "Test my Raspberry Pi's pins and parts" skill can check those. Offer to fix the
  code on this computer, copy it again (step 1) and re-run.
- **Stopped at the time limit:** something waited for hardware or input. Look for a loop
  without an end or a sensor that never answers.

## 4. Run it

To run the program itself (not its tests), use
`ssh -o BatchMode=yes PI '~/.local/bin/sovra-pi call run_command command="cd ~/sovra-projects/NAME && .venv/bin/python main.py" timeout_seconds=60'`
(adjust the command). It stops at the time limit, so it suits programs that finish. Say
what it printed. For something that should keep running, such as a web page or a sensor
logger, offer to make it a service of the account's own (`systemctl --user`) and explain
that first.

Programs that drive pins change real hardware: say what the person should see happen,
and remind them of the safe-wiring basics (3.3 V pins, a resistor with every LED, switch
off before rewiring).

## Always finish with a plain message

Your last message must be words to the person, never a tool call. After the last command
has run, say in two or three plain sentences what you did and whether it worked, then list
what they can do next, one short line each. Never end the turn on a command's output: a
list of terminal cards with no words leaves people not knowing whether it worked or what
to do now.
