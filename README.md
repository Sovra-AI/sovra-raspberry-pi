# Sovra Raspberry Pi plugin

An official [Sovra](https://github.com/Sovra-AI/SovraHarness) plugin for the Raspberry Pi
(Pi 5, 4, 3, Zero, 400, 500 and Compute Modules) and the Raspberry Pi Pico family.

## What it does

- **Set up my Raspberry Pi**: finds the Pi on your network, sets up password-free
  sign-in and installs Sovra's small Pi helper (`sovra-pi`).
- **Set up my Pico**: installs MicroPython on a Pico plugged in by USB and checks it.
- **Build something for my Raspberry Pi**: writes a program for your exact board's pins,
  copies it over and starts it.
- **Test a project on my Raspberry Pi**: runs your project's tests on the Pi.
- **Test my Raspberry Pi's pins and parts**: lights, buttons, I2C, SPI, serial and camera.
- **Show my Raspberry Pi's pins**: a pin map for your exact model.
- **Check on my Raspberry Pi**: temperature, power, memory, space, services and logs.
- **Disconnect my Raspberry Pi**: removes Sovra's helper and sign-in.

## Use it

1. In Sovra open **Plugins → Made by Sovra** and choose **Install** on *Raspberry Pi*.
2. Press **Code for my Raspberry Pi** (or **Pico**). Sovra opens **Code** with a project
   for the board.
3. Say what you want ("blink the LED on pin 17"), check the changes, press **Deploy**.

Every command that changes your computer or the Pi shows a card first, and nothing runs
until you allow it.

## The `sovra-pi` helper

This repository also builds `sovra-pi`, a small MCP server the set-up skill installs on
the Pi so Sovra can read its health and test its pins safely. Release builds for 64-bit
and 32-bit ARM are attached to each GitHub release.

## License

MIT. See [LICENSE](LICENSE).
