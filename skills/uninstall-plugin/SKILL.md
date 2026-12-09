---
name: uninstall-plugin
description: Use when someone wants to disconnect Sovra from their Raspberry Pi or Pico, remove the sovra-pi helper and Sovra's sign-in key from a Pi, or clean up after removing the Raspberry Pi plugin.
metadata:
  sovra-title: Disconnect my Raspberry Pi
  sovra-example: Remove Sovra's helper and sign-in from my Raspberry Pi, but keep my projects
---

# Disconnect a Raspberry Pi or Pico

Find out what the person wants: disconnect one Pi, all of them, or clean up a Pico. A Pi
computer, Pi Zero, keyboard computer or Compute Module is disconnected over the network.
A Pico is cleaned up on this computer, because nothing was installed on the board except
the person's programs. If they only installed the plugin and never set up a Pi or Pico,
nothing needs undoing: they can simply choose **Remove** on the Plugins page.

Run every step yourself with the `run_terminal_command` tool (each shows an approval card).
Never paste commands for them to run. Before deleting anything, say what it is and whether
it can be got back.

## A Raspberry Pi

Find each Pi Sovra set up: `grep -A3 '^# sovra-raspberry-pi' ~/.ssh/config`. The `Host`
line after each match is its short name, PI below. Work through one Pi at a time, in this
order, because the last step removes Sovra's access to it.

1. **Projects.** List them: `ssh -o BatchMode=yes PI 'ls ~/sovra-projects'`. Ask whether
   to keep them (the default), copy them to this computer first
   (`scp -o BatchMode=yes -r PI:sovra-projects ~/sovra-projects-from-PI`), or delete them
   (`ssh -o BatchMode=yes PI 'rm -r ~/sovra-projects'`). Deleting cannot be undone: ask
   twice.
2. **Services made for projects.** If any of the account's own services were made for a
   project during setup, list them with
   `ssh -o BatchMode=yes PI 'systemctl --user list-unit-files --state=enabled'`, and stop
   and remove only those the person confirms.
3. **The helper.**
   `ssh -o BatchMode=yes PI 'rm -f ~/.local/bin/sovra-pi && rm -rf ~/.cache/sovra-pi-install'`.
   Nothing else on the Pi depends on it; it ran only while answering.
4. **Settings changed during setup.** Turning on I2C, SPI or the serial port, adding the
   account to groups, and system packages stay as they are unless the person asks to undo
   one; other projects may rely on them. Undo only those named in the setup chat, one at a
   time, with the person's agreement.
5. **Sovra's sign-in key on the Pi** (last, because it removes access):
   `ssh -o BatchMode=yes PI "sed -i '/ sovra-raspberry-pi\$/d' ~/.ssh/authorized_keys"`.
   This removes only the line Sovra added; other keys stay. Skip it if sign-in worked
   without a Sovra key during setup (the entry has no `IdentityFile` line).
6. **This computer.**
   - Remove the Pi's entry from `~/.ssh/config`: show the block (the `# sovra-raspberry-pi`
     line and the indented lines after it) and, once they agree, remove exactly those lines
     with an editing command that keeps a backup, such as
     `cp ~/.ssh/config ~/.ssh/config.before-sovra-removal` first.
   - Forget the Pi's identity: `ssh-keygen -R ADDRESS` (the `HostName` from that block).
   - When no Sovra Pi is left, delete the key itself:
     `rm -f ~/.ssh/sovra_pi_ed25519 ~/.ssh/sovra_pi_ed25519.pub ~/.cache/sovra-pi/askpass`.
   - If they added the Pi under **Connections** (a program `ssh PI ~/.local/bin/sovra-pi
     serve`), tell them to remove that connection there too.
7. **Check.** `ssh -o BatchMode=yes -o ConnectTimeout=8 -i ~/.ssh/sovra_pi_ed25519 -o IdentitiesOnly=yes ACCOUNT@ADDRESS true`
   should now say `Permission denied` (before the key file is deleted). An offline Pi keeps
   its helper and key until it is switched on again: list it as still to do.

## A Pico

Nothing was installed on the Pico except the person's programs and MicroPython.

- Programs stay unless they ask; the old `main.py` is kept as `previous_main.py` on the
  Pico and in `~/sovra-pico/backups` on this computer.
- Removing MicroPython is not needed and not recommended.
- On this computer: `pipx uninstall mpremote`, or `rm -r ~/.local/share/sovra-mpremote`,
  removes mpremote if it was installed for this; `~/.cache/sovra-pico` holds the
  downloaded MicroPython and can be deleted. Keep `~/sovra-pico` (their programs and
  backups) unless they ask.

## Always finish with a plain message

Your last message must be words to the person, never a tool call. After the last command
has run, say in two or three plain sentences what you did and whether it worked, then list
what they can do next, one short line each. Name each Pi that was cleaned up, what was
kept on purpose, and anything still to do (an offline Pi, a connection to remove). Never
end the turn on a command's output.
