#!/usr/bin/env node
// Summarises the line coverage that `make coverage` measured, per crate, and
// writes the badge for the README (issues #59 and #60).
//
//   node tools/coverage.mjs SUMMARY [--table FILE] [--badge FILE]
//
// SUMMARY is the JSON export of `cargo llvm-cov report --json --summary-only`.
// The table is Markdown, so CI can append it to the job summary as it is;
// `--table FILE` also writes it into FILE.
// `--badge FILE` writes the shields.io endpoint badge (https://shields.io/badges/endpoint-badge),
// which the deployment publishes as coverage/badge.json.
import { readFileSync, writeFileSync } from "node:fs";
import path from "node:path";
import { fileURLToPath } from "node:url";

// The crate of a file: the directory below crates/.
const crateOf = (filename) => filename.split(path.sep).join("/").match(/(?:^|\/)crates\/([^/]+)\//)?.[1] ?? "other";

const percent = (covered, count) => (count === 0 ? 100 : (100 * covered) / count);

// Lines covered and counted per crate, sorted by name, and in total.
export const perCrate = (summary) => {
  const crates = new Map();
  for (const file of summary.data[0].files) {
    const crate = crateOf(file.filename);
    const lines = crates.get(crate) ?? { covered: 0, count: 0 };
    lines.covered += file.summary.lines.covered;
    lines.count += file.summary.lines.count;
    crates.set(crate, lines);
  }
  const { covered, count } = summary.data[0].totals.lines;
  return {
    crates: [...crates.entries()]
      .sort(([a], [b]) => a.localeCompare(b))
      .map(([crate, lines]) => ({ crate, ...lines, percent: percent(lines.covered, lines.count) })),
    total: { covered, count, percent: percent(covered, count) }
  };
};

export const table = ({ crates, total }) => {
  const row = (name, { covered, count, percent }) => `| ${name} | ${covered} / ${count} | ${percent.toFixed(2)} % |`;
  return [
    "| Crate | Lines covered | Line coverage |",
    "| --- | ---: | ---: |",
    ...crates.map((lines) => row(`\`${lines.crate}\``, lines)),
    row("**Total**", total)
  ].join("\n");
};

// From red to bright green in steps of ten percent, as shields.io's own coverage badges.
const COLOURS = [
  [90, "brightgreen"],
  [80, "green"],
  [70, "yellowgreen"],
  [60, "yellow"],
  [50, "orange"]
];

// Rounded down, like the threshold, so the badge never claims more than was measured.
export const badge = (linePercent) => {
  const whole = Math.floor(linePercent);
  return {
    schemaVersion: 1,
    label: "coverage",
    message: `${whole} %`,
    color: COLOURS.find(([least]) => whole >= least)?.[1] ?? "red"
  };
};

const main = (args) => {
  const option = (name) => (args.includes(name) ? args[args.indexOf(name) + 1] : undefined);
  const summaryFile = args.find((arg, i) => !arg.startsWith("--") && !args[i - 1]?.startsWith("--"));
  if (!summaryFile) {
    console.error("Usage: node tools/coverage.mjs SUMMARY [--table FILE] [--badge FILE]");
    process.exit(2);
  }
  const coverage = perCrate(JSON.parse(readFileSync(summaryFile, "utf8")));
  console.log(table(coverage));
  if (option("--table")) writeFileSync(option("--table"), `${table(coverage)}\n`);
  if (option("--badge")) writeFileSync(option("--badge"), `${JSON.stringify(badge(coverage.total.percent))}\n`);
};

if (process.argv[1] && path.resolve(process.argv[1]) === fileURLToPath(import.meta.url)) main(process.argv.slice(2));
