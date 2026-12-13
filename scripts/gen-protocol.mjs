#!/usr/bin/env node
// Generates packages/protocol/schema.json and packages/protocol/src/index.ts
// from the Rust wire types. The schema comes from `tess-protocol`'s schema
// binary (schemars), never from a second source.
//
//   node scripts/gen-protocol.mjs                 write both files
//   node scripts/gen-protocol.mjs --check         fail if either file is stale
//   node scripts/gen-protocol.mjs --check --schema <path>   check against another schema
//
// `--schema` skips the Rust emitter; the staleness test uses it to point the
// check at a mutated schema on disk.

import { execFileSync } from "node:child_process";
import { readFileSync, writeFileSync } from "node:fs";
import { dirname, join, resolve } from "node:path";
import { fileURLToPath } from "node:url";

import { renderTypeScript } from "../packages/protocol/tools/render.mjs";

const root = join(dirname(fileURLToPath(import.meta.url)), "..");
const schemaPath = join(root, "packages", "protocol", "schema.json");
const typesPath = join(root, "packages", "protocol", "src", "index.ts");

const args = process.argv.slice(2);
const check = args.includes("--check");
const schemaFlag = args.indexOf("--schema");
const schemaOverride = schemaFlag >= 0 ? resolve(process.cwd(), args[schemaFlag + 1] ?? "") : null;

function emitSchema() {
  return execFileSync(
    "cargo",
    ["run", "--quiet", "-p", "tess-protocol", "--bin", "protocol-schema", "--features", "schema"],
    { cwd: root, encoding: "utf8" },
  );
}

function read(path) {
  try {
    return readFileSync(path, "utf8");
  } catch {
    return null;
  }
}

/** The first line where two documents disagree, 1-based. */
function firstDifference(committed, generated) {
  const left = committed.split("\n");
  const right = generated.split("\n");
  for (let index = 0; index < Math.max(left.length, right.length); index += 1) {
    if (left[index] !== right[index]) {
      return {
        line: index + 1,
        committed: left[index] ?? "<end of file>",
        generated: right[index] ?? "<end of file>",
      };
    }
  }
  return null;
}

function report(path, difference) {
  console.error(`${path}:${difference.line}: generated output is stale`);
  console.error(`  committed: ${difference.committed}`);
  console.error(`  generated: ${difference.generated}`);
}

function checkFile(path, generated) {
  const committed = read(path);
  if (committed === null) {
    console.error(`${path}: missing; run node scripts/gen-protocol.mjs`);
    return false;
  }
  const difference = firstDifference(committed, generated);
  if (difference) {
    report(path, difference);
    return false;
  }
  return true;
}

const schemaText = schemaOverride ? readFileSync(schemaOverride, "utf8") : emitSchema();
const schema = JSON.parse(schemaText);
const typesText = renderTypeScript(schema);

if (!check) {
  writeFileSync(schemaPath, schemaText);
  writeFileSync(typesPath, typesText);
  console.log(`Wrote ${schemaPath}`);
  console.log(`Wrote ${typesPath}`);
  process.exit(0);
}

let ok = true;
if (!schemaOverride) {
  ok = checkFile(schemaPath, schemaText) && ok;
}
ok = checkFile(typesPath, typesText) && ok;

if (!ok) {
  console.error("\nRun: node scripts/gen-protocol.mjs");
  process.exit(1);
}
console.log("Protocol schema and TypeScript types are up to date.");
