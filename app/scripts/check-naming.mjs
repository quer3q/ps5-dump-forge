// Checks naming.ts's `patchName` with a plain `node` (type stripping).

import assert from "node:assert/strict";

const { patchName, bytes, STEM_MAX } = await import("../src/naming.ts");
const none = new Set();

assert.equal(patchName("[Astro Bot]-[PPSA01234]", none), "[Astro Bot]-[PPSA01234]-patch.pkg");
assert.equal(patchName("Game", new Set(["game-patch.pkg", "game-patch-2.pkg"])), "Game-patch-3.pkg");
for (const base of [`[${"Long title ".repeat(4)}ab]-[PPSA10408]`, `[${"\u30b2".repeat(16)}]-[PPSA10408]`]) {
  const name = patchName(base, none);
  assert.ok(bytes(name.slice(0, -4)) <= STEM_MAX, name);
  assert.ok(name.endsWith("]-[PPSA10408]-patch.pkg"), name);
}
assert.ok(bytes(patchName("PPSA10408" + "x".repeat(60), none).slice(0, -4)) <= STEM_MAX);

console.log("naming.ts: ok");
