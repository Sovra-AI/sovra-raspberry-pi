# Sovra Raspberry Pi plugin

An official [Sovra](https://github.com/Sovra-AI/SovraHarness) plugin for the Raspberry Pi
boards below. Memory size, board revision, keyboard layout and a desktop kit stay on the
same board. A bare chip, a carrier board or an accessory is not its own board.

## Boards

- **Pi computers.** Pi 5, Pi 4, Pi 3, Pi 2, and the original Pi 1 (Model A, Model B, A+ and B+). Sovra reaches them over the network. Model A and Model B have a 26-pin header. The later computers have a 40-pin header.
- **Pi Zero.** Zero, Zero W, Zero WH, Zero 2 W and Zero 2 WH. Sovra reaches them over the network. The pins follow the 40-pin layout. Some are sold without pins fitted.
- **Keyboard computers.** Pi 400, Pi 500 and Pi 500+. Sovra reaches them over the network. The 40-pin connector is at the back and turned around. The 500+ already has its system on the internal drive. 400 and 500 kits include a prepared card.
- **Compute Modules.** CM5, CM4, CM4S, CM3+, CM3, CM1 and Compute Module Zero, including each Lite module, which has no built-in storage. Sovra reaches them over the network once the module is on a carrier and running. There is no single pin map: the carrier board decides the sockets.
- **Pico boards.** Pico, Pico H, Pico W, Pico WH, Pico 2, Pico 2 with headers, Pico 2 W and Pico 2 W with headers. Sovra reaches them by USB. They use the Pico edge pins, not a Pi header.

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
2. Press **Build for my Pi** and say what you want, for example "blink the LED
   on pin 17". Sovra writes it, copies it to the Pi or Pico and starts it.

Every command that changes your computer or the Pi shows a card first, and nothing runs
until you allow it.

## The `sovra-pi` helper

This repository also builds `sovra-pi`, a small MCP server the set-up skill installs on
the Pi so Sovra can read its health and test its pins safely. Release builds for 64-bit
and 32-bit ARM are attached to each GitHub release.

## License

MIT. See [LICENSE](LICENSE).
