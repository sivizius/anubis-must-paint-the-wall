# Desktop app

From version 2.0.0, the game is also a native program for Linux, Windows and macOS: a window of its own, no browser
and no web view. It plays the same game as the
[browser version](https://sivizius.github.io/anubis-must-paint-the-wall/), with the same controls, music and sound
effects.

## Download and start it

Download the archive for your system from the
[latest release](https://github.com/sivizius/anubis-must-paint-the-wall/releases/latest), unpack it and start the
program inside:

| System                                     | Archive                              | Start                            |
| ------------------------------------------ | ------------------------------------ | -------------------------------- |
| Linux, x86_64 (glibc 2.35 or newer)        | `…-x86_64-unknown-linux-gnu.tar.gz`  | `./anubis-must-paint-the-wall`   |
| Linux, 64-bit ARM (glibc 2.35 or newer)    | `…-aarch64-unknown-linux-gnu.tar.gz` | `./anubis-must-paint-the-wall`   |
| Windows 10 or 11, x86_64                   | `…-x86_64-pc-windows-msvc.zip`       | `anubis-must-paint-the-wall.exe` |
| macOS 11 or later, Apple silicon and Intel | `…-universal-apple-darwin.zip`       | *Anubis MUST Paint the Wall.app* |

- **Windows** may warn that it protected your PC from an unrecognised app, as the program is not signed: choose
  *More info*, then *Run anyway*.
- **macOS** refuses to open the app the first time, as it is not notarised by Apple: right-click (or Control-click)
  it, choose *Open* and confirm; on macOS 15 and later, choose *Open Anyway* under *System Settings → Privacy &
  Security* after the first try. Or, in the Terminal:
  `xattr -d com.apple.quarantine "/Applications/Anubis MUST Paint the Wall.app"`.
- **Linux** needs X11 or Wayland, ALSA and libudev, which desktop distributions have. The archive's `README.txt`
  shows how to add the game, with its icon, to your applications.
- **With Nix** (Linux and macOS): `nix run github:sivizius/anubis-must-paint-the-wall#desktop`.

[INSTALL.md](https://github.com/sivizius/anubis-must-paint-the-wall/blob/main/INSTALL.md#desktop-app) has the
details, including the libraries on Linux and building the program yourself.

## What is different from the browser

- **Full screen** with `F` or `F11`, or start it with `--full-screen`. `--help` lists every key.
- **It pauses when its window loses the focus** or is minimised, and stays paused when you come back: press `P`,
  `Esc` or Start, or click into the window, to continue.
- **Sound** starts straight away; no key press needed. `M` and `N` switch the music and the sound effects.
- **Gamepads** are found as soon as they are plugged in, with the same buttons as in the browser, and rumble while
  Anubis carries or pets the cat (`V` switches that off).
- **Share** copies the line about your day and the link to the clipboard.
- **Your settings** (the paint, music, sound effects and rumble) are kept in your configuration directory:
  `~/.config/anubis-must-paint-the-wall` on Linux, `~/Library/Application Support/anubis-must-paint-the-wall` on
  macOS and `%APPDATA%\anubis-must-paint-the-wall` on Windows. They are separate from the browser's.
- The two [secrets](Player-Guide#secrets) need a deep press, which only the browser version knows.
- The text uses the font Noto Sans, built into the program, rather than your browser's font.

## Troubleshooting

See the [FAQ](FAQ#desktop-app): no sound, a gamepad that does nothing, and a game that paused by itself.
