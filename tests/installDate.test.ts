import { test } from "node:test";
import assert from "node:assert/strict";
import { byInstallDate, formatInstallDate } from "../src/lib/installDate.ts";

const families = [
  { name: "Unknown", installedAt: null },
  { name: "Beta", installedAt: 100 },
  { name: "Alpha", installedAt: 100 },
  { name: "Missing", installedAt: null },
  { name: "Gamma", installedAt: 200 },
];

test("newest first, then alphabetical ties and undated families", () => {
  assert.deepEqual(
    families.toSorted(byInstallDate("newest")).map((f) => f.name),
    ["Gamma", "Alpha", "Beta", "Missing", "Unknown"],
  );
});

test("oldest first still puts unknown dates last and keeps ties alphabetical", () => {
  assert.deepEqual(
    families.toSorted(byInstallDate("oldest")).map((f) => f.name),
    ["Alpha", "Beta", "Gamma", "Missing", "Unknown"],
  );
});

test("dates are written the way the app language does it", () => {
  const noon = new Date(2026, 11, 24, 12, 0).getTime();
  assert.match(formatInstallDate(noon, "en"), /Dec 24, 2026/);
  assert.match(formatInstallDate(noon, "de"), /24\.12\.2026/);
});
