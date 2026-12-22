import assert from "node:assert/strict";
import test from "node:test";
import { byInstallDate } from "../src/lib/installDate.ts";

const families = [
  { name: "Unknown", installedAt: null },
  { name: "Beta", installedAt: 100 },
  { name: "Alpha", installedAt: 100 },
  { name: "Missing", installedAt: null },
  { name: "Gamma", installedAt: 200 },
];

test("newest first, then alphabetical ties and undated families", () => {
  assert.deepEqual(families.toSorted(byInstallDate("newest")).map(f => f.name),
    ["Gamma", "Alpha", "Beta", "Missing", "Unknown"]);
});

test("oldest first still puts unknown dates last and keeps ties alphabetical", () => {
  assert.deepEqual(families.toSorted(byInstallDate("oldest")).map(f => f.name),
    ["Alpha", "Beta", "Gamma", "Missing", "Unknown"]);
});
