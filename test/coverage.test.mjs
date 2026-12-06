import assert from "node:assert/strict";
import { describe, it } from "node:test";
import { badge, perCrate, table } from "../tools/coverage.mjs";

const file = (filename, covered, count) => ({ filename, summary: { lines: { covered, count } } });
const summary = {
  data: [
    {
      files: [
        file("/src/crates/game-render/src/cat.rs", 10, 10),
        file("/src/crates/game-core/src/day.rs", 8, 10),
        file("/src/crates/game-core/src/rng.rs", 2, 10)
      ],
      totals: { lines: { covered: 20, count: 30 } }
    }
  ]
};

describe("the coverage summary", () => {
  it("adds up the lines of each crate", () => {
    const { crates, total } = perCrate(summary);
    assert.deepEqual(
      crates.map(({ crate, covered, count }) => [crate, covered, count]),
      [
        ["game-core", 10, 20],
        ["game-render", 10, 10]
      ]
    );
    assert.equal(crates[0].percent, 50);
    assert.equal(total.count, 30);
  });

  it("is a Markdown table with a total", () => {
    const lines = table(perCrate(summary)).split("\n");
    assert.equal(lines.length, 5);
    assert.equal(lines[2], "| `game-core` | 10 / 20 | 50.00 % |");
    assert.equal(lines[4], "| **Total** | 20 / 30 | 66.67 % |");
  });
});

describe("the coverage badge", () => {
  it("is in the shields.io endpoint format, rounded down", () => {
    assert.deepEqual(badge(79.9), { schemaVersion: 1, label: "coverage", message: "79 %", color: "yellowgreen" });
  });

  it("is coloured by the coverage", () => {
    assert.equal(badge(100).color, "brightgreen");
    assert.equal(badge(90).color, "brightgreen");
    assert.equal(badge(89.99).color, "green");
    assert.equal(badge(55).color, "orange");
    assert.equal(badge(12).color, "red");
  });
});
