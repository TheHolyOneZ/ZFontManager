import { test } from "node:test";
import assert from "node:assert/strict";
import { studioPaths } from "../src/lib/studio.ts";
import { TEXT, library, of } from "./fixtures.ts";

test("a family opens in the studio with its upright regular face", () => {
  const faces = of(library(), TEXT);
  assert.deepEqual(studioPaths(faces), ["/fonts/OTF/SourceSerif4-Regular.otf"]);
  const noRegular = faces.filter((f) => f.weight !== 400);
  assert.deepEqual(studioPaths(noRegular), ["/fonts/OTF/SourceSerif4-Light.otf"]);
  assert.deepEqual(studioPaths(faces.filter((f) => f.italic)), ["/fonts/OTF/SourceSerif4-It.otf"]);
  assert.deepEqual(studioPaths([]), []);
});
