import assert from "node:assert/strict";
import { spawnSync } from "node:child_process";
import { readFileSync, rmSync, writeFileSync } from "node:fs";
import { createRequire } from "node:module";
import { dirname, join } from "node:path";
import { test } from "node:test";
import { fileURLToPath } from "node:url";

import { nodeKindStyle } from "../dist/src/index.js";
import { renderCss, renderTs, validate } from "../../../scripts/gen-tokens.mjs";

const packageDir = join(dirname(fileURLToPath(import.meta.url)), "..");
const root = join(packageDir, "..", "..");
const require = createRequire(import.meta.url);

const document = JSON.parse(readFileSync(join(packageDir, "tokens.json"), "utf8"));
const tokens = validate(document);
const css = readFileSync(join(packageDir, "tokens.css"), "utf8");
const ts = readFileSync(join(packageDir, "tokens.ts"), "utf8");

test("tokens.css and tokens.ts are exactly what tokens.json renders", () => {
  assert.equal(css, renderCss(tokens));
  assert.equal(ts, renderTs(tokens));
});

test("every emitted custom property is --tessera-* and has the JSON value", () => {
  const emitted = [...css.matchAll(/^\s+(--[a-z0-9-]+):\s*(.+);$/gm)];
  assert.equal(emitted.length, tokens.length);

  const declared = new Map(tokens.map((token) => [`--tessera-${token.name}`, token.value]));
  for (const [, name, value] of emitted) {
    assert.ok(name.startsWith("--tessera-"), `unexpected prefix: ${name}`);
    assert.equal(declared.get(name), value, `${name} does not match tokens.json`);
  }

  assert.ok(!css.includes("--ep-"), "no inspiration-product prefix");
  assert.ok(!css.includes("--vs-"), "no stray prefix");
});

test("the generator rejects a token that is not a plain lowercase name", () => {
  assert.throws(
    () => validate({ tokens: [{ name: "--ep-bg", value: "red" }] }),
    /lowercase-hyphen/,
  );
  assert.throws(() => validate({ tokens: [{ name: "bgColor", value: "red" }] }), /lowercase-hyphen/);
  assert.throws(
    () => validate({ tokens: [{ name: "bg", value: "red" }, { name: "bg", value: "blue" }] }),
    /duplicate/,
  );
  assert.throws(() => validate({ tokens: [{ name: "bg", value: " " }] }), /needs a value/);
});

test("nodeKindStyle covers exactly the generated NodeKind union", () => {
  const schema = JSON.parse(
    readFileSync(join(root, "packages", "protocol", "schema.json"), "utf8"),
  );
  const kinds = schema.$defs.NodeKind.enum;
  assert.deepEqual(Object.keys(nodeKindStyle).sort(), [...kinds].sort());
});

test("a missing NodeKind row fails to compile", () => {
  const fixture = join(packageDir, ".incomplete-kind-style.ts");
  writeFileSync(
    fixture,
    [
      'import type { NodeKind } from "@tessera/protocol";',
      "",
      "// Missing every kind but one: Record<NodeKind, number> must reject this.",
      "const incomplete: Record<NodeKind, number> = { workspace: 1 };",
      "",
    ].join("\n"),
  );

  try {
    const tsc = require.resolve("typescript/bin/tsc");
    const result = spawnSync(
      process.execPath,
      [
        tsc,
        "--noEmit",
        "--strict",
        "--target",
        "ES2022",
        "--module",
        "nodenext",
        "--moduleResolution",
        "nodenext",
        fixture,
      ],
      { cwd: packageDir, encoding: "utf8" },
    );

    assert.notEqual(result.status, 0, "an incomplete design map must not compile");
    assert.match(`${result.stdout}${result.stderr}`, /NodeKind|missing/i);
  } finally {
    rmSync(fixture, { force: true });
  }
});
