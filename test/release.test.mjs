import assert from "node:assert/strict";
import { spawnSync } from "node:child_process";
import { readFileSync } from "node:fs";
import { describe, it } from "node:test";

const root = new URL("../", import.meta.url);
const { version } = JSON.parse(readFileSync(new URL("package.json", root), "utf8"));
const releaseNotes = (v) => spawnSync("bash", ["tools/release-notes.sh", v], { cwd: root, encoding: "utf8" });

describe("releases", () => {
  it("have release notes in CHANGELOG.md for the current version", () => {
    const result = releaseNotes(version);
    assert.equal(result.status, 0, result.stderr);
    assert.match(result.stdout, /^### (Added|Changed|Fixed)/m);
  });

  it("use the same version everywhere", () => {
    const nix = readFileSync(new URL("nix/package.nix", root), "utf8");
    assert.match(nix, new RegExp(`version = "${version.replaceAll(".", "\\.")}";`));
  });

  it("fail for versions without release notes", () => {
    assert.notEqual(releaseNotes("0.0.0").status, 0);
  });
});
