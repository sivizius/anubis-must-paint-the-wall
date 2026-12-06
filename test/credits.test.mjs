import assert from "node:assert/strict";
import { readdirSync, readFileSync } from "node:fs";
import { describe, it } from "node:test";

const root = new URL("../", import.meta.url);
const read = (file) => readFileSync(new URL(file, root), "utf8");
const credits = read("CREDITS.md");
const ASSET_DIRECTORIES = ["assets/audio/", "assets/music/"];

// Every asset (all files but the directory's README) as "assets/…/name".
const assets = ASSET_DIRECTORIES.flatMap((dir) =>
  readdirSync(new URL(dir, root))
    .filter((file) => file !== "README.md")
    .map((file) => dir + file)
);

// The file names CREDITS.md names in backticks, with ranges such as
// `step-wood-1.mp3` … `step-wood-5.mp3` written out.
const credited = () => {
  const names = new Set([...credits.matchAll(/`(?:assets\/(?:audio|music)\/)?([^`/]+\.(?:mp3|json))`/g)].map((m) => m[1]));
  const range = /`(?:assets\/audio\/)?([a-z-]+)-(\d+)\.mp3` … `(?:assets\/audio\/)?\1-(\d+)\.mp3`/g;
  for (const [, stem, from, to] of credits.matchAll(range)) {
    for (let n = Number(from); n <= Number(to); n++) names.add(`${stem}-${n}.mp3`);
  }
  return names;
};

describe("credits", () => {
  it("name every recording and melody in CREDITS.md", () => {
    assert.ok(assets.length > 20);
    const names = credited();
    for (const asset of assets) assert.ok(names.has(asset.split("/").pop()), `${asset} has no credits entry`);
  });

  it("are in the README, naming every source", () => {
    const readme = read("README.md");
    assert.match(readme, /^## Credits$/m);
    for (const name of ["Lane", "Verdi", "freemaster2", "George Miquilena", "Tsester", "Heismark", "Insanejeff", "Kenney"]) {
      assert.ok(readme.includes(name), `the README does not credit ${name}`);
    }
  });

  it("ship with the release archive", () => {
    assert.match(read(".github/workflows/release.yml"), /cp [^\n]*CREDITS\.md/);
  });

  it("are shown in the game", () => {
    const panel = read("crates/game-render/src/credits.rs");
    for (const name of ["Lane", "Verdi", "Insanejeff", "Kenney"]) assert.ok(panel.includes(name), name);
  });
});

describe("audio files", () => {
  const serviceWorker = read("crates/game-web/www/sw.js");
  const samples = read("crates/game-web/src/audio/samples.rs");
  const melodies = read("crates/game-web/src/audio/score.rs");

  it("are all played by the game and cached for offline play", () => {
    for (const asset of assets) {
      const [, kind, file] = asset.split("/");
      const stem = file.replace(/\.[a-z0-9]+$/, "");
      assert.ok((kind === "audio" ? samples : melodies).includes(`"${stem}"`), `${asset} is not used`);
      assert.ok(serviceWorker.includes(`"./${kind}/${file}"`), `${asset} is not cached`);
    }
  });
});
