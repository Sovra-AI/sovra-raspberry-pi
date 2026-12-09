# Install sovra-pi on the Raspberry Pi

The helper program is one file, `sovra-pi`, published on
<https://github.com/Sovra-AI/sovra-raspberry-pi/releases>. These steps install the newest
release on the Pi for its own account only (no administrator password), in
`~/.local/bin/sovra-pi`. Run each numbered step as its own `run_terminal_command` call, and
stop and explain if one fails. PI is the Pi's short name from `~/.ssh/config`.

1. **Find the right download.** Run
   `ssh -o BatchMode=yes PI 'uname -m; getconf LONG_BIT'`. The first line is the processor,
   the second whether its system is 64-bit or 32-bit. Choose TARGET:

   | `uname -m` | `getconf LONG_BIT` | TARGET | Typical boards |
   | --- | --- | --- | --- |
   | `aarch64` | `64` | `aarch64-unknown-linux-musl` | Pi 5, 4, 3, 400, 500, 500+, Zero 2 W, and Compute Modules of those generations, on 64-bit Raspberry Pi OS |
   | `aarch64`, `armv7l` or `armv8l` | `32` | `armv7-unknown-linux-musleabihf` | Pi 2, 3, 4, 5, Zero 2 W, and Compute Modules of those generations, on 32-bit Raspberry Pi OS |
   | `armv6l` | `32` | `arm-unknown-linux-musleabihf` | Pi 1, Zero, Zero W, Compute Module 1 |

   The processor line decides the download, not the name on the box. A Compute Module uses the same row as the Pi it is built from. Anything else (for example `x86_64`) is not a Raspberry Pi: stop and say so kindly.

2. **Find the newest version.** Run
   `curl -fsSL https://api.github.com/repos/Sovra-AI/sovra-raspberry-pi/releases/latest`
   on this computer and read `tag_name` (for example `v0.1.0`). VERSION is the tag without
   the `v`. If GitHub says the rate limit was exceeded, wait a few minutes and try again.

3. **Download it and its fingerprint on the Pi** (substitute VERSION and TARGET):

   ```sh
   ssh -o BatchMode=yes PI 'mkdir -p ~/.cache/sovra-pi-install && cd ~/.cache/sovra-pi-install && curl -fsSLO https://github.com/Sovra-AI/sovra-raspberry-pi/releases/download/vVERSION/sovra-pi-VERSION-TARGET.tar.gz && curl -fsSLO https://github.com/Sovra-AI/sovra-raspberry-pi/releases/download/vVERSION/sovra-pi-VERSION-TARGET.tar.gz.sha256'
   ```

   If the Pi can't reach the internet (`Could not resolve host`), download both files on
   this computer instead, into `~/.cache/sovra-pi-install`, check them there (step 4, with
   `shasum -a 256 -c` on macOS), then copy them over with
   `ssh -o BatchMode=yes PI 'mkdir -p ~/.cache/sovra-pi-install' && scp -o BatchMode=yes ~/.cache/sovra-pi-install/sovra-pi-VERSION-TARGET.tar.gz* PI:.cache/sovra-pi-install/`.

4. **Check the fingerprint.**
   `ssh -o BatchMode=yes PI 'cd ~/.cache/sovra-pi-install && sha256sum -c sovra-pi-VERSION-TARGET.tar.gz.sha256'`.
   It must print `OK`. If it does not, delete the folder
   (`ssh -o BatchMode=yes PI 'rm -r ~/.cache/sovra-pi-install'`), tell the person the
   download was damaged or tampered with, and do not continue.

5. **Install it.**

   ```sh
   ssh -o BatchMode=yes PI 'cd ~/.cache/sovra-pi-install && tar -xzf sovra-pi-VERSION-TARGET.tar.gz && mkdir -p ~/.local/bin && install -m 0755 sovra-pi-VERSION-TARGET/sovra-pi ~/.local/bin/sovra-pi && rm -r ~/.cache/sovra-pi-install'
   ```

6. **Confirm.** Run `ssh -o BatchMode=yes PI '~/.local/bin/sovra-pi --version'`. It prints
   `sovra-pi VERSION`. Always call it by its full path, `~/.local/bin/sovra-pi`: commands
   sent over `ssh` don't read the account's usual settings, so the short name may not work.

To **update** later, repeat these steps with the newer version. Nothing else needs
restarting: `sovra-pi` only runs while it is answering.

## Build it instead

Only when there is no ready-made download, or the person prefers to build from source. On
the Pi this needs Rust (`ssh -o BatchMode=yes PI 'cargo --version'`; if missing, explain
that Rust from <https://rustup.rs> is needed and ask whether to install it). Building takes
a long time on small Pis (over half an hour on a Pi Zero). Then run:

```sh
ssh -o BatchMode=yes PI 'cargo install --locked --git https://github.com/Sovra-AI/sovra-raspberry-pi --root ~/.local'
```
