#!/usr/bin/env node
// Checks that spec cross-references resolve.
//
//   node scripts/check-refs.mjs
//
// Fails on:
//   - an unresolved `NN §X` or `NN §X.Y` reference
//   - a duplicate heading number inside one document
//   - a subsection numbered `.0` (there is no §12.0 in a §12.1–§12.7 scheme)
//   - a spec document with no section in docs/spec/INDEX.md
//
// Zero dependencies. Prints `file:line: message` for every failure.

import { readdirSync, readFileSync } from "node:fs";
import { dirname, join, relative } from "node:path";
import { fileURLToPath } from "node:url";

const root = join(dirname(fileURLToPath(import.meta.url)), "..");
const specDir = join(root, "docs", "spec");
const indexFile = join(specDir, "INDEX.md");

/** All markdown files, skipping build and VCS noise. */
function markdownFiles(dir = root, out = []) {
  for (const entry of readdirSync(dir, { withFileTypes: true })) {
    if (entry.name === ".git" || entry.name === "node_modules" || entry.name === "dist") continue;
    const path = join(dir, entry.name);
    if (entry.isDirectory()) markdownFiles(path, out);
    else if (entry.name.endsWith(".md")) out.push(path);
  }
  return out;
}

/**
 * Headings, ignoring fenced code blocks so example headings cannot leak in.
 * Returns { sections: Map<string, {line, text}>, subsections: Map<string, ...> }.
 */
function headings(text) {
  const sections = new Map();
  const subsections = new Map();
  let inFence = false;
  const lines = text.split("\n");
  lines.forEach((line, i) => {
    if (/^\s*```/.test(line)) {
      inFence = !inFence;
      return;
    }
    if (inFence) return;
    let m = /^##\s+(\d+|[A-Z])\.\s+(.+?)\s*$/.exec(line);
    if (m) {
      sections.set(m[1], { line: i + 1, text: m[2] });
      return;
    }
    m = /^###\s+(\d+|[A-Z])\.(\d+)\s+(.+?)\s*$/.exec(line);
    if (m) {
      subsections.set(`${m[1]}.${m[2]}`, { line: i + 1, text: m[3] });
    }
  });
  return { sections, subsections };
}

const failures = [];
const fail = (file, line, message) =>
  failures.push(`${relative(root, file)}:${line}: ${message}`);

// ---- spec documents: number -> parsed headings ----
const docs = new Map();
for (const name of readdirSync(specDir)) {
  const m = /^(\d{2})-.+\.md$/.exec(name);
  if (!m) continue;
  const file = join(specDir, name);
  const text = readFileSync(file, "utf8");
  const parsed = headings(text);
  docs.set(m[1], { file, text, ...parsed });

  const seen = new Map();
  for (const [key, value] of parsed.sections) seen.set(key, value);
  for (const [key, value] of parsed.subsections) {
    if (key.endsWith(".0")) fail(file, value.line, `subsection "${key}" numbered .0`);
    if (seen.has(key)) fail(file, value.line, `duplicate heading number "${key}"`);
    seen.set(key, value);
  }
  // A top-level section repeated under `##` is already collapsed by the Map,
  // so count raw occurrences to catch `## 17.` twice.
  const counts = new Map();
  let inFence = false;
  for (const [i, line] of text.split("\n").entries()) {
    if (/^\s*```/.test(line)) {
      inFence = !inFence;
      continue;
    }
    if (inFence) continue;
    const s = /^##\s+(\d+|[A-Z])\.\s+/.exec(line);
    if (!s) continue;
    const key = s[1];
    const n = (counts.get(key) ?? 0) + 1;
    counts.set(key, n);
    if (n === 2) fail(file, i + 1, `duplicate section number "## ${key}."`);
  }
}

// ---- references ----
const refRe = /\b(\d{2})\s*§\s*(\d+|[A-Z])(?:\.(\d+))?/g;
for (const file of markdownFiles()) {
  const lines = readFileSync(file, "utf8").split("\n");
  lines.forEach((line, i) => {
    let m;
    refRe.lastIndex = 0;
    while ((m = refRe.exec(line))) {
      const [, doc, section, sub] = m;
      const target = docs.get(doc);
      if (!target) {
        fail(file, i + 1, `reference "${m[0]}" names no spec document`);
        continue;
      }
      const key = sub ? `${section}.${sub}` : section;
      const found = target.sections.has(key) || target.subsections.has(key);
      if (!found) {
        fail(file, i + 1, `reference "${m[0]}" does not resolve in ${doc}`);
      }
    }
  });
}

// ---- INDEX coverage: every heading of every document has a row ----
const indexText = readFileSync(indexFile, "utf8");
const indexBlocks = new Map();
{
  let current = null;
  for (const line of indexText.split("\n")) {
    const heading = /^##\s+(\d{2})\s+—/.exec(line);
    if (heading) {
      current = heading[1];
      indexBlocks.set(current, []);
      continue;
    }
    if (/^##\s+/.test(line)) current = null;
    if (current) indexBlocks.get(current).push(line);
  }
}
for (const [num, doc] of docs) {
  const block = (indexBlocks.get(num) ?? []).join("\n");
  if (!indexBlocks.has(num)) {
    fail(indexFile, 1, `document ${num} has no section in INDEX.md`);
    continue;
  }
  for (const key of [...doc.sections.keys(), ...doc.subsections.keys()]) {
    const re = new RegExp(`§${key.replace(".", "\\.")}\\s*\\|`);
    if (!re.test(block)) fail(indexFile, 1, `INDEX.md is missing §${key} of document ${num}`);
  }
}

if (failures.length > 0) {
  for (const f of failures) console.error(f);
  console.error(`\n${failures.length} reference problem(s).`);
  process.exit(1);
}
console.log("All references resolve, no duplicate headings, no .0 subsections, INDEX covers every document.");
