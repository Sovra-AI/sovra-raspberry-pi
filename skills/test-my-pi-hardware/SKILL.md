---
name: test-my-pi-hardware
description: Use when someone wants to test their Raspberry Pi's pins, a light, a button, a sensor or display on I2C, the serial port, SPI or the camera — to find out whether the hardware and their wiring work.
metadata:
  sovra-title: Test my Raspberry Pi's pins and parts
  sovra-example: Check whether the light and the temperature sensor on my Raspberry Pi are wired up right
---

# Test a Raspberry Pi's pins and parts

Test one thing at a time, and tell the person what you expect to happen before each test
("The light should come on for three seconds."). This needs a Pi computer, Pi Zero,
keyboard computer or Compute Module set up with the "Set up my Raspberry Pi" skill. For a
Pico, use the "Set up my Pico" skill instead.

The wiring numbers below are the **40-pin header**: Pi computers from the Model A+ and
Model B+ onward, every Pi Zero, and the keyboard computers (400, 500 and 500+). An original
Pi 1 Model A or Model B has a 26-pin header. The light example on physical pin 11 is the
same there, but Model B revision 1 changes physical pins 3, 5 and 13, so read that board's
pin map before any I2C wiring. A Compute Module has no pin map of its own: do not use these
numbers. Use the carrier board's diagram.

## How to work

- Run every command yourself with the `run_terminal_command` tool; each one shows the
  person an approval card. Never paste commands into the chat for them to run.
- Find the Pi: run `grep -A3 '^# sovra-raspberry-pi' ~/.ssh/config`. The `Host` line after
  each match is a Pi's short name, PI below. With none, offer the setup skill and stop.
- Each test runs as `ssh -o BatchMode=yes PI '~/.local/bin/sovra-pi call TOOL key=value …'`
  and prints JSON with `ok`, a plain `summary` and `data`. Base what you say on those.
- Before any wiring, show the pins: `pinout` (this Pi's own map) gives each physical pin's
  job and GPIO number. If the person would like a picture, use the "Show my Raspberry Pi's pins" skill.

## Wiring safely

Say these in your own words before the person touches any wires:

1. **Switch the Pi off and unplug it before changing wires.** Plug it back in afterwards.
2. **Pins use 3.3 volts.** Never connect a 5 V pin (physical pins 2 and 4) to a GPIO pin,
   and never connect a motor, relay coil or 5 V sensor output straight to a GPIO pin.
3. **Every LED needs a resistor** (220–330 Ω) in line with it, or it and the pin can burn
   out. The LED's longer leg goes towards the GPIO pin.
4. **Pin numbers have two meanings.** Physical pin 11 is GPIO 17 in code. Count physical
   pins from pin 1, the one with a square pad, next to the board's corner.
5. Remove other add-on boards from the pins being tested.

## Tests

### Read the pins (changes nothing)

- `gpio_info`: the GPIO chips and which lines are already used by something (and what).
- `gpio_read gpio=N`: whether a pin is high (3.3 V) or low (0 V).

**A button.** Wire one side of a push button to **3.3 V (physical pin 1)** and the other side
to **GPIO 17 (physical pin 11)**, plus a **10 kΩ resistor from pin 11 to ground (pin 9)** so
the pin reads low when the button is up. Read `gpio_read gpio=17` with the button up (low),
then ask them to hold it down and read again (high).

### Switch a pin on briefly (asks first)

`gpio_write gpio=N value=true duration_ms=3000` drives the pin high (3.3 V) for up to
10 seconds, then lets it go again, so nothing stays switched on. `value=false` drives it low.
It refuses pins that I2C, SPI or the serial port are using while those are switched on, and
the add-on board pins (GPIO 0 and 1); `force=true` overrides that, only if the person is sure.

**An LED.** Wire **GPIO 17 (pin 11) → 330 Ω resistor → LED long leg**, and the **LED short
leg → ground (pin 9)**. Run `gpio_write gpio=17 value=true duration_ms=3000` and ask whether
it lit. If not: unplug, then check the LED's direction, the resistor and the pin numbers.

### Find sensors and screens on I2C (changes nothing)

Wire the device's **VCC (or VIN) to 3.3 V (pin 1)**, **GND to ground (pin 6)**, **SDA to pin
3** and **SCL to pin 5**. Run `i2c_scan` (bus 1). It lists the addresses that answered and
what usually lives there ("0x76: probably a BME280 weather sensor"). If I2C is switched off,
it says so; turning it on is `sudo raspi-config nonint do_i2c 0` (ask first, then run it
with `ssh -o BatchMode=yes PI '…'`). Nothing found usually means SDA and SCL are swapped or a
wire is loose.

### The serial port (asks first; needs a jumper wire)

Connect **one jumper wire from TX (pin 8) to RX (pin 10)**, nothing else on those pins.
Run `uart_loopback`. It sends a short message out and checks it comes back. If the port is
used for a login console or switched off, the answer says how to fix it.

### SPI (asks first; needs a jumper wire)

Connect **one jumper wire from MOSI (pin 19) to MISO (pin 21)**. Run `spi_loopback`. If SPI
is switched off, turning it on is `sudo raspi-config nonint do_spi 0`.

### The camera (changes nothing)

Run `camera_check`. It names each camera found ("imx708 (Camera Module 3)"). If none is
found: switch off, then check the ribbon cable is the right way round, pushed fully in, and
the latch closed. On a Pi 5, the cable needs the narrower Pi 5 end.

### Everything at once (changes nothing)

`self_test` runs every check (power, temperature, storage, pins, buses, camera, account
permissions) with a fix for each problem.

## After testing

Remind the person to switch off before taking wires out. If a test showed the account
can't use the pins (`groups` or "may not use"), offer the fix from the answer:
`sudo usermod -aG gpio,i2c,spi,dialout,video ACCOUNT`, then a new sign-in.

## Always finish with a plain message

Your last message must be words to the person, never a tool call. After the last command
has run, say in two or three plain sentences what you did and whether it worked, then list
what they can do next, one short line each. Never end the turn on a command's output: a
list of terminal cards with no words leaves people not knowing whether it worked or what
to do now.
