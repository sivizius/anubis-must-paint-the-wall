# FAQ

## Which browsers work?

Current versions of Firefox, Chrome, Edge and Safari, on desktop and mobile. The game is a plain web page and needs no
plug-ins or accounts.

## Is there a version without a browser?

Yes: from version 2.0.0, the [desktop app](Desktop-App) is a native program for Linux, Windows and macOS. Download it
from the [latest release](https://github.com/sivizius/anubis-must-paint-the-wall/releases/latest), or play it with
`nix run github:sivizius/anubis-must-paint-the-wall#desktop`.

## How do I play on my phone?

Open the game and turn the phone sideways: landscape gives the biggest view. Use the d-pad on the left and the
**Paint** button on the right; the small buttons next to it pause the game and switch to full screen. You can also
install it as an app (see below).

## Why is there no full-screen button?

The button only appears where the browser supports full screen for web pages. iPhones only allow it for videos;
there, [install the game](https://github.com/sivizius/anubis-must-paint-the-wall/blob/main/INSTALL.md#install-it-as-a-web-app)
to play it in full screen. An installed game already runs in full screen, so it doesn't need the button either. On
a computer, press `F`. A gamepad can't switch to full screen: browsers only allow it after a key press, click or tap.

## How do I share my result?

Press **Share** on the end screen (or `S`). Phones and some computers open their share sheet, with a picture of the
wall where the app you share with takes one. Elsewhere, the text and the link are copied to the clipboard, ready to
paste.

## My gamepad does nothing

Browsers only report a gamepad after you have pressed one of its buttons while the page is open, so press any
button first. The Gamepad API also needs a secure page: the online version is fine, but when serving the game
yourself, use `http://localhost` or HTTPS. For the desktop app, see [below](#desktop-app).

## How do I install it as an app?

See [Install it as a web app](https://github.com/sivizius/anubis-must-paint-the-wall/blob/main/INSTALL.md#install-it-as-a-web-app).
Installed, it starts in full screen and works offline.

## The game didn't update

The installed game starts from its offline copy and fetches updates in the background, so a new version arrives the
next time you start it.

## Does the game collect any data?

No. It loads nothing from other sites, has no analytics, and sends nothing anywhere. It only remembers your chosen
paint and whether music, sound effects and vibration are on: in your browser's local storage, or, for the desktop
app, in a folder in your configuration directory (see the [desktop app](Desktop-App)).

## Is the five-minute day too short?

An automated player finishes in about three minutes, and CI checks that it always finishes in time. The
[player guide](Player-Guide) has a strategy. If it still feels too hard, open an issue.

## Desktop app

### Windows or macOS won't start it

The program is not signed by Microsoft nor notarised by Apple. On Windows, choose *More info*, then *Run anyway*
when SmartScreen warns. On macOS, right-click the app and choose *Open* the first time, or remove the quarantine flag
with `xattr -d com.apple.quarantine "/Applications/Anubis MUST Paint the Wall.app"`. The
[desktop app](Desktop-App) page has the details.

### There is no sound

The game plays through the system's default sound output and stays silent if it finds none when it starts (started
from a terminal, it says so). Check that the music (`M`) and sound effects (`N`) are on, and that the default output
is the one you listen to; then start the game again. On Linux, it plays through ALSA, which PipeWire or PulseAudio
pass on to your speakers on most desktops.

### My gamepad does nothing in the desktop app

Plug it in and press a button: the game finds gamepads while it runs. On Linux, it reads them from `/dev/input`,
which the desktop session opens to the user at the screen; started some other way (over SSH, in a container), your
user needs read and write access to the gamepad's `/dev/input/event*`. On Windows, it supports XInput gamepads (Xbox
and compatible).

### The game paused by itself

The desktop app pauses whenever its window loses the focus or is minimised, so the day doesn't pass while you are
elsewhere. It stays paused when you come back: press `P`, `Esc` or Start, or click into the window, to continue.

## I found a security problem

We handle security in the open: see the
[security policy](https://github.com/sivizius/anubis-must-paint-the-wall/blob/main/SECURITY.md).
