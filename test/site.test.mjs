import assert from "node:assert/strict";
import { existsSync, readFileSync } from "node:fs";
import { describe, it } from "node:test";

const root = new URL("../", import.meta.url);
const html = readFileSync(new URL("index.html", root), "utf8");

describe("index.html", () => {
  it("references files that exist", () => {
    const refs = [...html.matchAll(/(?:src|href)="([^"]+)"/g)].map((m) => m[1]);
    assert.ok(refs.length > 0);
    for (const ref of refs) assert.ok(existsSync(new URL(ref, root)), `${ref} is missing`);
  });

  it("contains the elements the game looks up", () => {
    for (const id of ["game", "btn-paint", "dpad"]) assert.match(html, new RegExp(`id="${id}"`));
  });

  it("has a mobile viewport", () => {
    assert.match(html, /<meta name="viewport"[^>]*width=device-width/);
  });
});
