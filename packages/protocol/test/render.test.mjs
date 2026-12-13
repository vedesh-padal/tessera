import assert from "node:assert/strict";
import { spawnSync } from "node:child_process";
import { mkdtempSync, readFileSync, writeFileSync } from "node:fs";
import { tmpdir } from "node:os";
import { dirname, join } from "node:path";
import { test } from "node:test";
import { fileURLToPath } from "node:url";

import { HANDLED, IGNORED, collectKeywords, renderTypeScript } from "../tools/render.mjs";

const packageDir = join(dirname(fileURLToPath(import.meta.url)), "..");
const root = join(packageDir, "..", "..");
const schema = JSON.parse(readFileSync(join(packageDir, "schema.json"), "utf8"));
const committed = readFileSync(join(packageDir, "src", "index.ts"), "utf8");

function check(schemaPath) {
  return spawnSync(
    process.execPath,
    ["scripts/gen-protocol.mjs", "--check", "--schema", schemaPath],
    { cwd: root, encoding: "utf8" },
  );
}

test("every keyword in the committed schema is handled or explicitly ignored", () => {
  const known = new Set([...HANDLED, ...IGNORED]);
  const used = collectKeywords(schema);

  assert.deepEqual(
    [...used].filter((keyword) => !known.has(keyword)),
    [],
    "the renderer must handle every keyword schemars emits",
  );
});

test("the committed types are exactly what the committed schema renders", () => {
  assert.equal(renderTypeScript(schema), committed);
});

test("an unknown keyword throws with its name and JSON path", () => {
  const broken = { "x-protocol-version": 1, $defs: { Example: { allOf: [] } } };

  assert.throws(() => renderTypeScript(broken), /allOf/);
  assert.throws(() => renderTypeScript(broken), /\$defs\/Example/);
});

test("a changed schema makes --check fail with the first differing line", () => {
  const mutated = structuredClone(schema);
  mutated.$defs.HealthResult.properties.diskBytes = { type: "integer" };
  mutated.$defs.HealthResult.required.push("diskBytes");

  const directory = mkdtempSync(join(tmpdir(), "tessera-schema-"));
  const mutatedPath = join(directory, "schema.json");
  writeFileSync(mutatedPath, JSON.stringify(mutated, null, 2));

  const result = check(mutatedPath);

  assert.equal(result.status, 1);
  assert.match(result.stderr, /index\.ts:\d+: generated output is stale/);
  assert.match(result.stderr, /diskBytes/);
});
