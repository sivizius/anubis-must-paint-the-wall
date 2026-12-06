# FAQ

## Which browsers work?

Current versions of Firefox, Chrome, Edge and Safari, on desktop and mobile. The game is a plain web page and needs no
plug-ins or accounts.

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
yourself, use `http://localhost` or HTTPS.

## How do I install it as an app?

See [Install it as a web app](https://github.com/sivizius/anubis-must-paint-the-wall/blob/main/INSTALL.md#install-it-as-a-web-app).
Installed, it starts in full screen and works offline.

## The game didn't update

The installed game starts from its offline copy and fetches updates in the background, so a new version arrives the
next time you start it.

## Does the game collect any data?

No. It loads nothing from other sites, has no analytics, and sends nothing anywhere. It only remembers your chosen
paint in your browser's local storage.

## Is the five-minute day too short?

An automated player finishes in about three minutes, and CI checks that it always finishes in time. The
[player guide](Player-Guide) has a strategy. If it still feels too hard, open an issue.

## I found a security problem

We handle security in the open: see the
[security policy](https://github.com/sivizius/anubis-must-paint-the-wall/blob/main/SECURITY.md).
