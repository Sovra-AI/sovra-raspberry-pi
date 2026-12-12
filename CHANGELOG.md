# Changelog

All notable changes to this plugin are written here.

## [Unreleased]

### Fixed

- Update rmcp to 3.12.1 to include upstream request-validation and server-startup fixes.

## [0.2.0] - 2026-12-12

- Support the original Raspberry Pi Model A and Model B, with their 26-pin headers and everyday board names.
- Update rmcp and refresh vulnerable or yanked dependencies so the Pi plugin passes its advisory gate.
- Refresh the README with installation steps, screenshots and a full guide to supported
  boards and skills.

- The board list is checked one by one: each board appears once, in the right family
  (Pi computers, Pi Zero, keyboard computers, Compute Modules or Pico boards), on the
  right connection (network, or USB for a Pico) and with that family's pins (40-pin,
  26-pin, Pico edge, or none until a Compute Module's carrier is known).
- The readme and the skill guides name those same families and the same jobs: set up a
  Pi, set up a Pico, build, test a project, test pins and parts, show pins, check
  health, and disconnect.
- Everyday words "pi 1 b" and "pi 1 a" find the original 26-pin Model B and Model A.
- The readme check fails if it names a board family or a job the plugin does not ship.

## [0.1.0]

- First release: set up a Raspberry Pi or Pico, build something for it, test projects,
  pins and parts on it, show its pins, check on it and disconnect it.
- `sovra-pi`, a small MCP helper for the Pi, built for 64-bit and 32-bit ARM.
