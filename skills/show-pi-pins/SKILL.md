---
name: show-pi-pins
description: Use when someone asks which pin is which on a Raspberry Pi or Pico — a pinout, GPIO numbers, where power, ground, I2C, SPI or the serial port are — or wants a picture of the pins to keep or print. Works without a Pi connected.
metadata:
  sovra-title: Show my Raspberry Pi's pins
  sovra-example: Show me a picture of the GPIO pins on a Raspberry Pi Pico W
---

# Show a Raspberry Pi's pins

Every board's pin picture is already drawn and comes with this skill, in the `pinouts`
folder. Nothing needs to be connected or installed.

## 1. Find the board

Work out which board the person means. Use the file named after it:

| They say | File |
| --- | --- |
| Pi 5 | `pinouts/pi-5.svg` |
| Pi 4 (the Model B) | `pinouts/pi-4-b.svg` |
| Pi 400, 500, 500+ | `pinouts/pi-400.svg`, `pinouts/pi-500.svg`, `pinouts/pi-500-plus.svg` |
| Pi 3 Model B+, B, A+ | `pinouts/pi-3-b-plus.svg`, `pinouts/pi-3-b.svg`, `pinouts/pi-3-a-plus.svg` |
| Pi 2 | `pinouts/pi-2-b.svg` |
| Pi 1 Model B+, A+ | `pinouts/pi-1-b-plus.svg`, `pinouts/pi-1-a-plus.svg` |
| Original Pi 1 Model B | `pinouts/pi-1-b-p1-rev1.svg` and `pinouts/pi-1-b-p1-rev2.svg` (the board's revision decides which; pins 3, 5 and 13 differ), plus `pinouts/pi-1-b-p5.svg` |
| Original Pi 1 Model A | `pinouts/pi-1-a-p1-rev2.svg`, plus `pinouts/pi-1-a-p5.svg` |
| Zero, Zero W, Zero WH, Zero 2 W, Zero 2 WH | `pinouts/zero.svg`, `pinouts/zero-w.svg`, `pinouts/zero-wh.svg`, `pinouts/zero-2-w.svg`, `pinouts/zero-2-wh.svg` |
| Pico, Pico H, Pico W, Pico WH | `pinouts/pico.svg`, `pinouts/pico-h.svg`, `pinouts/pico-w.svg`, `pinouts/pico-wh.svg` |
| Pico 2, Pico 2 W (with or without headers) | `pinouts/pico-2.svg`, `pinouts/pico-2-w.svg`, `pinouts/pico-2-headers.svg`, `pinouts/pico-2-w-headers.svg` |
| A Pi computer, Pi Zero or keyboard computer, exact model unknown | `pinouts/connector-j8.svg` (the 40-pin header on Pi computers from the A+ and B+ onward, every Pi Zero, and the 400, 500 and 500+). Do not use it for an original Pi 1 Model A or Model B: those are 26-pin. |

- "Pi 4" means the Pi 4 Model B, not the 400; "Zero 2" means the Zero 2 W.
- If they don't say, and a Pi is set up (`grep -A3 '^# sovra-raspberry-pi' ~/.ssh/config`
  finds one), you may ask the Pi:
  `ssh -o BatchMode=yes PI '~/.local/bin/sovra-pi call pinout'` names its board. Otherwise
  ask which board they have; the model is printed on the board.
- **Compute Modules** have no pins of their own: their pins come out on a carrier board.
  Explain that, and ask which carrier board they use. The CM4 and CM5 IO boards have the
  40-pin header (`pinouts/connector-j8.svg`); for others, the carrier's own documentation is
  needed. Never guess.

## 2. Read the picture and save it

1. Read the file with `load_skill`, with this skill's name and the file's path (for
   example `pinouts/pico-w.svg`) as `resource`.
2. Save it with `save_artifact`: `kind` `picture`, `language` `svg`, `title` like
   "Raspberry Pi Pico W pins", and `content` the file's text **exactly as read**, from
   `<svg` to `</svg>`. Never redraw, shorten or edit it.
3. Check the result says `saved: true`. If it does, tell the person the picture is saved in
   their library, where they can open it in the browser or print it. If saving isn't
   available, describe the pins in words instead (step 3).

## 3. Explain it in plain words

Alongside the picture, say the few things that matter for their question, for example:

- **Two kinds of number.** Physical pins are counted on the board from pin 1 (square pad);
  GPIO numbers are what code uses. Physical pin 11 is GPIO 17 on the 40-pin header; on a
  Pico, physical pin 20 is GPIO 15.
- **Colours** in the picture: blue is a GPIO pin, red is power, grey is ground, amber is
  reserved or a control pin.
- **Usual jobs:** I2C on GPIO 2 and 3 (pins 3 and 5), the serial port on GPIO 14 and 15
  (pins 8 and 10), SPI on GPIO 7–11 (pins 19, 21, 23, 24 and 26). On a Pico, many pins can
  do I2C or a serial port; GPIO 26–28 can also read analogue voltages.
- **Safety:** pins use 3.3 V. Never connect 5 V or a motor straight to a GPIO pin, use a
  resistor with every LED, and switch off before changing wires. On keyboard computers (400, 500
  and 500+) the connector is at the back and turned round: count from the printed pin 1.

## Always finish with a plain message

Your last message must be words to the person, never a tool call. After saving the
picture, say in two or three plain sentences what you did and whether it worked, then list
what they can do next, one short line each (for example: test a light on a pin, find a
sensor on I2C).
