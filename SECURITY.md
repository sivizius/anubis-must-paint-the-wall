# Security policy

Anubis MUST Paint the Wall is a static browser game and a desktop app. It has no server and no accounts, sends
nothing anywhere, only keeps your settings on your device, and loads nothing from other sites, so the attack surface
is small. Still, if you find something, please report it.

## Supported versions

Only the latest version on the `main` branch, which is also what runs on
[GitHub Pages](https://sivizius.github.io/anubis-must-paint-the-wall/), receives fixes. For the desktop app, that
is the [latest release](https://github.com/sivizius/anubis-must-paint-the-wall/releases/latest).

## Reporting a vulnerability

We do security in the open. Found a problem? Tell everyone:

- [**open a public issue**](https://github.com/sivizius/anubis-must-paint-the-wall/issues/new?template=security.yml)
  with the security template, and/or
- post about it on the Fediverse. Shitposts are welcome; a link to the issue helps us find it.

Please include:

- what the problem is and what an attacker could do with it,
- steps to reproduce it, and
- affected files, browsers, systems or versions, if you know them.

You can expect a reply within a week, and a fix as soon as one is ready. You'll be credited unless you prefer
otherwise.

Prefer to keep it quiet until it's fixed? That's fine too:
[report it privately](https://github.com/sivizius/anubis-must-paint-the-wall/security/advisories/new)
through GitHub (*Security → Advisories*).

## In scope

- The game itself (page, game code, styles, web app files) and its deployment on GitHub Pages
- The desktop app and its release archives, including the Rust crates built into it
- The GitHub Actions workflows and the Nix packaging in this repository

Problems in browsers, operating systems, GitHub, or Nix itself should be reported to those projects; problems in a
Rust crate we use, to that crate (and to us, so we can update it).
