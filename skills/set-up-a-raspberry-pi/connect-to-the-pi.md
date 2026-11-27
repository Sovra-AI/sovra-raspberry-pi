# Find the Pi and connect to it

Run each numbered step as its own `run_terminal_command` call. Stop and explain in plain
words if one fails. In the commands below, replace ADDRESS, ACCOUNT and PI with the real
values as you learn them.

## 1. Find the Pi on the network

A Raspberry Pi set up with Raspberry Pi Imager answers to `NAME.local`, where NAME is the
computer name chosen in Imager. The usual name is `raspberrypi`.

Run:

```sh
ssh -o BatchMode=yes -o ConnectTimeout=8 -o StrictHostKeyChecking=accept-new raspberrypi.local true
```

Read the answer:

| The answer contains | Meaning | Next |
| --- | --- | --- |
| nothing (it succeeded) | Found, and sign-in already works with this computer's account name | ADDRESS is `raspberrypi.local`, ACCOUNT is this computer's account name (`id -un`); go to step 4 |
| `Permission denied` | Found; it needs the right account and sign-in | ADDRESS is `raspberrypi.local`; go to step 2 |
| `Could not resolve hostname`, `Name or service not known` | Not found by that name | See "If it isn't found" below |
| `Connection refused` | Found, but remote sign-in (SSH) is switched off | See "If remote sign-in is off" below |
| `timed out`, `No route to host` | Something with that name exists but doesn't answer | Check it is switched on and on the same network, then try again |

`StrictHostKeyChecking=accept-new` remembers the Pi's identity the first time, so later
connections refuse an impostor. If a later command says `REMOTE HOST IDENTIFICATION HAS
CHANGED`, stop: explain that the Pi's identity changed (for example after reinstalling its
system) and that you won't connect until they confirm it is their Pi. If they confirm, run
`ssh-keygen -R ADDRESS` and start this step again.

### If it isn't found

Ask, in plain words: "What name did you give your Pi when you set it up? It's the
'hostname' in Raspberry Pi Imager. If you don't know, I can look for it." Then:

- With a name, try `NAME.local` with the same command.
- To look for it, list nearby devices whose network hardware is made by Raspberry Pi:
  - macOS and Linux: `arp -a | grep -iE 'b8:27:eb|dc:a6:32|e4:5f:0?1|d8:3a:dd|28:cd:c1|2c:cf:67|88:a2:9e'`
  - Windows: `arp -a | findstr /i "b8-27-eb dc-a6-32 e4-5f-01 d8-3a-dd 28-cd-c1 2c-cf-67 88-a2-9e"`

  This only lists devices this computer has talked to recently. If nothing shows, ask the
  person to look in their router's list of connected devices for one called `raspberrypi`
  (or their Pi's name) and tell you its address, such as `192.168.1.42`.
- Try the address with the same command. It becomes ADDRESS.

If the Pi still isn't found, explain the usual causes: it's still starting (wait two
minutes after switching on), it's on a different Wi-Fi network, or Wi-Fi wasn't set up in
Imager. A network cable to the router is the surest fix.

### If remote sign-in is off

Remote sign-in (SSH) is switched off on new Pis unless it was turned on in Imager. It has to
be switched on once from the Pi itself: with a screen and keyboard on the Pi, open the
**Raspberry Pi menu → Preferences → Raspberry Pi Configuration → Interfaces**, switch
**SSH** on, and choose **OK**. Then try step 1 again.

## 2. Find the account name

Ask: "What's the account name on your Pi? Raspberry Pi Imager suggests this computer's
account name, `ACCOUNT_HERE`, so it's often the same." (Fill in the result of `id -un`.)
Older Pis set up before 2022 often use `pi`.

Then run:

```sh
ssh -o BatchMode=yes -o ConnectTimeout=8 ACCOUNT@ADDRESS true
```

If it succeeds, sign-in already works: go to step 4. If it says `Permission denied`, go to
step 3.

## 3. Set up sign-in without a password

Sovra's terminal can't type a password, so this makes a sign-in key for the Pi and installs
it once, using a small password window that the person types into. The password goes
straight to the Pi: it is not shown in chat, saved, or seen by Sovra.

1. **Make the key** (only if it doesn't exist yet):

   ```sh
   test -f ~/.ssh/sovra_pi_ed25519 || ssh-keygen -q -t ed25519 -N '' -C sovra-raspberry-pi -f ~/.ssh/sovra_pi_ed25519
   ```

2. **Make the password window.** On macOS:

   ```sh
   mkdir -p ~/.cache/sovra-pi && printf '%s\n' '#!/bin/sh' "exec osascript -e 'display dialog \"Type the password for your Raspberry Pi. It goes straight to the Pi and is not saved.\" with title \"Raspberry Pi sign-in\" default answer \"\" with hidden answer' -e 'text returned of result'" > ~/.cache/sovra-pi/askpass && chmod 700 ~/.cache/sovra-pi/askpass
   ```

   On Linux with a desktop, check `command -v zenity kdialog ssh-askpass`. Use the first
   one found:

   - zenity: `mkdir -p ~/.cache/sovra-pi && printf '%s\n' '#!/bin/sh' 'exec zenity --password --title="Raspberry Pi sign-in"' > ~/.cache/sovra-pi/askpass && chmod 700 ~/.cache/sovra-pi/askpass`
   - kdialog: the same, with `exec kdialog --password "Password for your Raspberry Pi"`
   - ssh-askpass: skip this step and use its full path (from `command -v ssh-askpass`) as
     the password window below.

   With none of these, or on Windows, go to "When nothing else works".

3. **Tell the person what is about to happen**, in chat, before the next command: "A small
   window will ask for your Pi's password. Type it there, not here in the chat. You have
   two minutes."

4. **Install the key**, with the password window:

   ```sh
   SSH_ASKPASS="$HOME/.cache/sovra-pi/askpass" SSH_ASKPASS_REQUIRE=force ssh -o ConnectTimeout=10 -o StrictHostKeyChecking=accept-new -o PubkeyAuthentication=no -o PreferredAuthentications=password,keyboard-interactive -o NumberOfPasswordPrompts=1 ACCOUNT@ADDRESS 'umask 077 && mkdir -p ~/.ssh && cat >> ~/.ssh/authorized_keys' < ~/.ssh/sovra_pi_ed25519.pub
   ```

   - `Permission denied`: the password or account name was wrong. Ask which, and repeat
     this step once or twice. Never ask for the password in chat.
   - `Permission denied (publickey)` straight away, with no window: the Pi accepts only
     keys, not passwords. Go to "When nothing else works".
   - A version error about `SSH_ASKPASS_REQUIRE`: this computer's sign-in program is too
     old for the password window. Go to "When nothing else works".

5. **Check it**, then remove the password window:

   ```sh
   ssh -o BatchMode=yes -o ConnectTimeout=8 -o IdentitiesOnly=yes -i ~/.ssh/sovra_pi_ed25519 ACCOUNT@ADDRESS true && rm -f ~/.cache/sovra-pi/askpass
   ```

### When nothing else works

If there is no password window, or the Pi accepts only keys, the key must be added on the
Pi itself. Tell the person plainly that this is the one step Sovra can't do for them, and
offer the easier way first.

- **Setting up a new SD card anyway?** Copy the key so they can paste it into Imager:
  `pbcopy < ~/.ssh/sovra_pi_ed25519.pub` on macOS (`wl-copy` or `xclip -selection
  clipboard` on Linux, `Get-Content $HOME\.ssh\sovra_pi_ed25519.pub | Set-Clipboard` on
  Windows; make the key with `ssh-keygen` as above first). Then, in **Raspberry Pi Imager →
  Edit settings → Services**, they switch on **Enable SSH**, choose **Allow public-key
  authentication only**, paste it into the box, and write the card. Warn first that writing
  a card erases everything on it.
- **Otherwise, with a USB stick:** copy the key onto it. Find the stick with `ls /Volumes`
  (macOS) or `ls /media/"$USER"` (Linux), then run
  `cp ~/.ssh/sovra_pi_ed25519.pub /Volumes/STICK/sovra-key.pub`. Ask the person to plug the
  stick into the Pi, open **Terminal** on the Pi (with its screen and keyboard), type this
  one line exactly, and press Enter:

  ```text
  mkdir -p ~/.ssh && cat /media/$USER/*/sovra-key.pub >> ~/.ssh/authorized_keys
  ```

  When they say it's done, run the check in step 3.5.

## 4. Save a short name for the Pi

PI is the Pi's own short name: the first part of ADDRESS (`raspberrypi` for
`raspberrypi.local`), or `pi` for a numeric address. If `grep -i '^Host PI$' ~/.ssh/config`
finds it already, add `-2` to the name.

Add the entry, with these lines exactly (leave out the two `Identit…` lines if sign-in
already worked in step 1 or 2 without making a key):

```sh
mkdir -p ~/.ssh && chmod 700 ~/.ssh && printf '\n# sovra-raspberry-pi\nHost PI\n  HostName ADDRESS\n  User ACCOUNT\n  IdentityFile ~/.ssh/sovra_pi_ed25519\n  IdentitiesOnly yes\n  ConnectTimeout 10\n  ServerAliveInterval 15\n' >> ~/.ssh/config && chmod 600 ~/.ssh/config
```

Then check it: `ssh -o BatchMode=yes PI 'uname -m; getconf LONG_BIT; cat /proc/device-tree/model; echo'`.
It prints the processor type, 32 or 64, and the Pi's model. Keep them for the install.
