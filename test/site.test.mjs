import assert from "node:assert/strict";
import { existsSync, readFileSync } from "node:fs";
import { describe, it } from "node:test";

// The page and its static files; the build adds the compiled game next to them.
const root = new URL("../crates/game-web/www/", import.meta.url);
const GENERATED = ["game_web.js", "game_web_bg.wasm"];
// The build copies the recordings and melodies from assets/ into audio/ and music/.
const assets = new URL("../assets/", import.meta.url);
const ASSET_DIRECTORIES = ["audio/", "music/"];
const exists = (file) =>
  GENERATED.includes(file) ||
  existsSync(new URL(file, ASSET_DIRECTORIES.some((dir) => file.startsWith(dir)) ? assets : root));
const html = readFileSync(new URL("index.html", root), "utf8");

describe("index.html", () => {
  it("references files that exist", () => {
    const refs = [...html.matchAll(/(?:src|href)="([^"]+)"/g)].map((m) => m[1]);
    assert.ok(refs.length > 0);
    for (const ref of refs) assert.ok(exists(ref), `${ref} is missing`);
  });

  it("contains the elements the game looks up", () => {
    for (const id of ["game", "btn-paint", "dpad", "btn-pause", "btn-full-screen"]) assert.match(html, new RegExp(`id="${id}"`));
  });

  it("has a mobile viewport", () => {
    assert.match(html, /<meta name="viewport"[^>]*width=device-width/);
  });
});

describe("web app", () => {
  const manifest = JSON.parse(readFileSync(new URL("manifest.webmanifest", root), "utf8"));
  const serviceWorker = readFileSync(new URL("sw.js", root), "utf8");

  it("links the manifest from index.html", () => {
    assert.match(html, /<link rel="manifest" href="manifest.webmanifest"/);
  });

  it("has a complete manifest", () => {
    for (const key of ["name", "short_name", "start_url", "display", "icons"]) assert.ok(manifest[key], key);
    const sizes = manifest.icons.map((icon) => icon.sizes);
    assert.ok(sizes.includes("192x192") && sizes.includes("512x512"), "192 and 512 pixel icons");
    assert.ok(manifest.icons.some((icon) => icon.purpose === "maskable"), "a maskable icon");
    for (const icon of manifest.icons) assert.ok(exists(icon.src), `${icon.src} is missing`);
  });

  it("caches every file the game needs for offline play", () => {
    const cached = [...serviceWorker.matchAll(/"\.\/([^"]*)"/g)].map((m) => m[1]).filter(Boolean);
    for (const file of cached) assert.ok(exists(file), `cached ${file} is missing`);
    for (const file of ["index.html", "game_web.js", "game_web_bg.wasm", "style.css", "manifest.webmanifest"]) {
      assert.ok(cached.includes(file), `${file} is not cached`);
    }
  });
});

describe("the page title", () => {
  it("is the game's name, without leftovers from the preview", () => {
    assert.match(html, /<title>Anubis MUST Paint the Wall<\/title>/);
  });
});
