<div align="center">

<a href="https://github.com/Sovra-AI/SovraHarness"><img src="https://raw.githubusercontent.com/Sovra-AI/SovraHarness/main/crates/sovra-ui/assets/branding/sovra-logo.svg" alt="Sovra logo" width="72"></a>

<h1>Sovra Raspberry Pi plugin</h1>

<p><strong>Build for your Raspberry Pi or Pico in Sovra, put it on the board, and check that it is healthy.</strong></p>

<p>
  <a href="https://github.com/Sovra-AI/SovraHarness"><img alt="Official Sovra plugin" src="https://img.shields.io/badge/Sovra-official%20plugin-7c3aed"></a>
  <a href="https://github.com/Sovra-AI/sovra-raspberry-pi/actions/workflows/ci.yml"><img alt="Checks" src="https://github.com/Sovra-AI/sovra-raspberry-pi/actions/workflows/ci.yml/badge.svg"></a>
  <a href="https://github.com/Sovra-AI/sovra-raspberry-pi/releases/latest"><img alt="Latest release" src="https://img.shields.io/github/v/release/Sovra-AI/sovra-raspberry-pi?color=7c3aed"></a>
  <a href="LICENSE"><img alt="License: MIT" src="https://img.shields.io/badge/license-MIT-blue"></a>
</p>

<p>
  <a href="#install">Install</a> ·
  <a href="#what-you-can-ask">What you can ask</a> ·
  <a href="#boards">Boards</a> ·
  <a href="#the-sovra-pi-helper">The <code>sovra-pi</code> helper</a> ·
  <a href="https://github.com/Sovra-AI/SovraHarness">Get Sovra</a>
</p>

<img src=".github/readme/card.png" alt="The Raspberry Pi plugin card in Sovra, with a button to choose a Raspberry Pi or Pico" width="860">

</div>

An official [Sovra](https://github.com/Sovra-AI/SovraHarness) plugin. Tell Sovra what you
want in ordinary words; it writes a program for your board, puts it there and starts it.

## Install

1. In Sovra, open **Plugins → Made by Sovra**.
2. Choose **Raspberry Pi**, select your board and follow the first steps Sovra shows.
3. For a Pi computer, enter its password once when asked. Then press **Start developing**
   and describe what you want, such as *“blink the LED on pin 17”*.

A Pico connects by USB and does not need a password.

<p align="center">
  <img src=".github/readme/flow.png" alt="Sovra's Raspberry Pi first steps, including the board address and Start developing button" width="860">
</p>

<p align="center"><sub>First steps shown for a Raspberry Pi. No board was connected for this picture.</sub></p>

## What you can ask

Each skill is also on Sovra's **Skills** page, where you can choose **Try the example**.

| Skill | Example request |
| --- | --- |
| [Set up my Raspberry Pi](skills/set-up-a-raspberry-pi/SKILL.md) | “Set up my Raspberry Pi so you can look after it for me” |
| [Set up my Pico](skills/set-up-a-pico/SKILL.md) | “Set up the Raspberry Pi Pico W I just plugged in and make its light blink” |
| [Build something for my Raspberry Pi](skills/build-for-my-pi/SKILL.md) | “Make an LED on pin 17 blink every second” |
| [Test a project on my Raspberry Pi](skills/test-a-pi-project/SKILL.md) | “Copy my weather station project to the Pi and check its tests” |
| [Test my Raspberry Pi's pins and parts](skills/test-my-pi-hardware/SKILL.md) | “Check whether the light and temperature sensor are wired up right” |
| [Show my Raspberry Pi's pins](skills/show-pi-pins/SKILL.md) | “Show me the GPIO pins on a Raspberry Pi Pico W” |
| [Check on my Raspberry Pi](skills/check-on-my-pi/SKILL.md) | “How is my Raspberry Pi doing? Is anything wrong with it?” |
| [Disconnect my Raspberry Pi](skills/uninstall-plugin/SKILL.md) | “Remove Sovra's helper and sign-in, but keep my projects” |

## Boards

- **Pi computers:** Pi 5, 4, 3, 2 and the original Pi 1 (Model A, Model B, A+ and B+).
  Sovra connects over the network. Model A and B have a 26-pin header; later computers
  have a 40-pin header.
- **Pi Zero:** Zero, Zero W, Zero WH, Zero 2 W and Zero 2 WH. Sovra connects over the
  network. Some are sold without pins fitted.
- **Keyboard computers:** Pi 400, 500 and 500+. The 40-pin connector is at the back and
  turned around. The 500+ has its system on the internal drive; 400 and 500 kits include
  a prepared card.
- **Compute Modules:** CM5, CM4, CM4S, CM3+, CM3, CM1 and Compute Module Zero, including
  Lite modules. A carrier board determines the sockets, so there is no single pin map.
- **Pico boards:** Pico, Pico H, Pico W, Pico WH, Pico 2, Pico 2 with headers, Pico 2 W
  and Pico 2 W with headers. Sovra connects by USB; these use edge pins, not a Pi header.

**Show my Raspberry Pi's pins** draws the connector for your exact model. Pin maps for
33 boards and connectors are in [`skills/show-pi-pins/pinouts`](skills/show-pi-pins/pinouts).

<p align="center">
  <img src="skills/show-pi-pins/pinouts/pi-5.svg" alt="Pin map of the Raspberry Pi 5's 40-pin connector" width="520">
</p>

## Safety

Anything that installs software or changes your computer or Pi shows a card first.
Nothing runs until you allow it. Disconnecting removes Sovra's helper and sign-in while
keeping your projects.

## The `sovra-pi` helper

This repository also builds `sovra-pi`, a small MCP server the setup skill installs on a
Pi so Sovra can read its health and test its pins. Release builds for 64-bit and 32-bit
ARM are attached to each [GitHub release](https://github.com/Sovra-AI/sovra-raspberry-pi/releases/latest).

What changed between versions is in the [changelog](CHANGELOG.md).

## License

[MIT](LICENSE).
