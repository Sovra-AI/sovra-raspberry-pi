<div align="center">

<a href="https://github.com/Sovra-AI/SovraHarness"><img src="https://raw.githubusercontent.com/Sovra-AI/SovraHarness/main/crates/sovra-ui/assets/branding/sovra-logo.svg" alt="Sovra logo" width="72"></a>

<h1>Sovra Raspberry Pi plugin</h1>

<p><strong>Build things for your Raspberry Pi or Pico in Sovra, put them on the board with one click, and keep it healthy.</strong></p>

<p>
  <a href="https://github.com/Sovra-AI/SovraHarness"><img alt="Official Sovra plugin" src="https://img.shields.io/badge/Sovra-official%20plugin-7c3aed"></a>
  <a href="https://github.com/Sovra-AI/sovra-raspberry-pi/actions/workflows/ci.yml"><img alt="Checks" src="https://github.com/Sovra-AI/sovra-raspberry-pi/actions/workflows/ci.yml/badge.svg"></a>
  <a href="https://github.com/Sovra-AI/sovra-raspberry-pi/releases/latest"><img alt="Latest release" src="https://img.shields.io/github/v/release/Sovra-AI/sovra-raspberry-pi?color=7c3aed"></a>
  <a href="LICENSE"><img alt="License: MIT" src="https://img.shields.io/badge/license-MIT-blue"></a>
</p>

<p>
  <a href="#install">Install</a> ·
  <a href="#what-you-can-ask">What you can ask</a> ·
  <a href="#pin-maps">Pin maps</a> ·
  <a href="#the-sovra-pi-helper">The <code>sovra-pi</code> helper</a> ·
  <a href="https://github.com/Sovra-AI/SovraHarness">Get Sovra</a>
</p>

<img src=".github/readme/card.png" alt="The Raspberry Pi plugin's card in Sovra: what it does, and a button for a Raspberry Pi or a Pico" width="860">

</div>

An official [Sovra](https://github.com/Sovra-AI/SovraHarness) plugin for the Raspberry Pi 5, 4, 3, Zero, 400, 500 and Compute Modules, and for the Raspberry Pi Pico family. You say what you want in ordinary words; Sovra writes the program for your exact board's pins, copies it over and starts it.

## Install

1. In Sovra, open **Plugins → Made by Sovra**.
2. On **Raspberry Pi**, answer **Which board do you have?** with one click. Sovra installs the plugin and shows the first steps for that board.
3. Type the Pi's password once, then press **Start developing** and say what you want, for example *“blink the LED on pin 17”*.

A Pico needs no password: plug it in by USB.

<p align="center">
  <img src=".github/readme/flow.png" alt="After choosing Raspberry Pi: three first steps, the board's address, and Start developing" width="860">
</p>

<p align="center"><sub>The first steps Sovra shows for a Raspberry Pi. No board was plugged in for this picture.</sub></p>

## What you can ask

Each skill also sits on Sovra's **Skills** page with a **Try the example** button.

<table>
  <tr><th align="left">Skill</th><th align="left">Say something like</th></tr>
  <tr><td><a href="skills/set-up-a-raspberry-pi/SKILL.md"><b>Set up my Raspberry Pi</b></a></td><td>“Set up my Raspberry Pi so you can look after it for me”</td></tr>
  <tr><td><a href="skills/set-up-a-pico/SKILL.md"><b>Set up my Pico</b></a></td><td>“Set up the Raspberry Pi Pico W I just plugged in and make its light blink”</td></tr>
  <tr><td><a href="skills/build-for-my-pi/SKILL.md"><b>Build something for my Raspberry Pi</b></a></td><td>“Make an LED on pin 17 of my Raspberry Pi blink every second”</td></tr>
  <tr><td><a href="skills/test-a-pi-project/SKILL.md"><b>Test a project on my Raspberry Pi</b></a></td><td>“Copy my weather station project to the Raspberry Pi and check its tests pass there”</td></tr>
  <tr><td><a href="skills/test-my-pi-hardware/SKILL.md"><b>Test my Raspberry Pi's pins and parts</b></a></td><td>“Check whether the light and the temperature sensor on my Raspberry Pi are wired up right”</td></tr>
  <tr><td><a href="skills/show-pi-pins/SKILL.md"><b>Show my Raspberry Pi's pins</b></a></td><td>“Show me a picture of the GPIO pins on a Raspberry Pi Pico W”</td></tr>
  <tr><td><a href="skills/check-on-my-pi/SKILL.md"><b>Check on my Raspberry Pi</b></a></td><td>“How is my Raspberry Pi doing? Is anything wrong with it?”</td></tr>
  <tr><td><a href="skills/uninstall-plugin/SKILL.md"><b>Disconnect my Raspberry Pi</b></a></td><td>“Remove Sovra's helper and sign-in from my Raspberry Pi, but keep my projects”</td></tr>
</table>

## Pin maps

**Show my Raspberry Pi's pins** draws the connector for your exact model. The maps for 33 boards and connectors live in [`skills/show-pi-pins/pinouts`](skills/show-pi-pins/pinouts).

<p align="center">
  <img src="skills/show-pi-pins/pinouts/pi-5.svg" alt="Pin map of the Raspberry Pi 5's 40-pin connector" width="520">
</p>

## The `sovra-pi` helper

This repository also builds `sovra-pi`, a small MCP server that the set-up skill installs on the Pi so Sovra can read its health and test its pins safely. Builds for 64-bit and 32-bit ARM are attached to each [release](https://github.com/Sovra-AI/sovra-raspberry-pi/releases/latest).

## Good to know

- Anything that installs software or changes your computer or the Pi shows a card first, and nothing runs until you allow it.
- **Disconnect my Raspberry Pi** removes Sovra's helper and sign-in and keeps your projects.
- What changed between versions is in the [changelog](CHANGELOG.md).

## License

[MIT](LICENSE).
