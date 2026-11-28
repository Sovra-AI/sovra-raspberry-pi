---
name: build-for-my-pi
description: Use when someone wants something new to run on their Raspberry Pi or Pico — blink a light, read a sensor, drive a motor, show something on a screen, serve a page — written for them and put on the board.
metadata:
  sovra-title: Build something for my Raspberry Pi
  sovra-example: Make an LED on pin 17 of my Raspberry Pi blink every second
---

# Build something for a Raspberry Pi or Pico

The easiest way is Sovra's **Code** workspace: on the plugin card press **Code for my
Raspberry Pi** (or **Code for my Pico**), or open **Code** and pick the board. Describe
what you want, check the changes, then press **Deploy** to copy it to the board, start it
and see its first output. Say this first, in one sentence, then help in chat if they'd
rather stay here.

When working in chat:

1. Confirm the board answers. Pi: `ssh -o BatchMode=yes <user>@<address> 'cat /proc/device-tree/model'`
   (use **Set up my Raspberry Pi** first if it doesn't). Pico: `mpremote connect list`
   (use **Set up my Pico** first if it isn't listed).
2. Use the exact model's pinout (the **Show my Raspberry Pi's pins** skill, or the
   official documentation on raspberrypi.com). Physical pin numbers and GPIO numbers
   differ: say which you mean. On a Pi 5 use `gpiozero`/`lgpio` (RPi.GPIO does not work
   there); on a Pico use MicroPython's `machine.Pin`.
3. Write the smallest program that works, in a project folder on this computer, with a
   README saying how to run it.
4. Deploy. Pi: `rsync -az --delete --exclude .git --exclude .venv ./ <user>@<address>:~/sovra/<project>/`,
   install what it needs (ask first), start it, and offer a systemd service for anything
   that should keep running. Pico: `mpremote connect <port> cp main.py :main.py` then
   `mpremote connect <port> reset`.
5. Show its first output and say how to stop it.

Treat pins, motors and power as physical: say what you will switch before running it,
and never drive a pin that might be wired to something the person hasn't described.

## Always finish with a plain message

Your last message must be words to the person, never a tool call. Say what now runs on the
board and how to see it, then list what they can do next, one short line each.
