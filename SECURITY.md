# Security policy

Anubis MUST Paint the Wall is a static browser game. It has no server, no accounts, stores no data and
loads nothing from other sites, so the attack surface is small. Still, if you find something, please report it.

## Supported versions

Only the latest version on the `main` branch, which is also what runs on
[GitHub Pages](https://sivizius.github.io/anubis-must-paint-the-wall/), receives fixes.

## Reporting a vulnerability

**Please do not open a public issue for security problems.**

Report it privately through GitHub instead:
[**Report a vulnerability**](https://github.com/sivizius/anubis-must-paint-the-wall/security/advisories/new)
(under *Security → Advisories* in the repository).

Please include:

- what the problem is and what an attacker could do with it,
- steps to reproduce it, and
- affected files, browsers or versions, if you know them.

You can expect an acknowledgement within a week. Once the problem is confirmed and fixed, it will be
published as a security advisory, crediting you unless you prefer otherwise.

## In scope

- The game itself (`index.html`, `game.js`, `style.css`) and its deployment on GitHub Pages
- The GitHub Actions workflows and the Nix packaging in this repository

Problems in browsers, GitHub, or Nix itself should be reported to those projects.
