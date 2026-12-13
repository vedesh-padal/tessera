#!/usr/bin/env node
// Regenerates docs/spec/INDEX.md from the level-2 headings of every spec document.
//
//   node scripts/gen-index.mjs           write docs/spec/INDEX.md
//   node scripts/gen-index.mjs --check   exit 1 if the file on disk is stale
//
// Why generated: the previous index was hand-maintained and drifted (TASK-002, audit C20).
// A section list derived from the headings cannot misdirect, because it is the headings.

import { readdirSync, readFileSync, writeFileSync } from "node:fs";
import { dirname, join } from "node:path";
import { fileURLToPath } from "node:url";

const root = join(dirname(fileURLToPath(import.meta.url)), "..");
const specDir = join(root, "docs", "spec");
const target = join(specDir, "INDEX.md");

const DOC_RE = /^(\d{2})-(.+)\.md$/;
// Numbered (`1`, `12.3`) or lettered appendix (`A`, `H.4`) headings.
const HEADING_RE = /^(#{2,3}) (\d+(?:\.\d+)*|[A-Z](?:\.\d+)?)\.?\s+(.+?)\s*$/;

/** @returns {{num: string, slug: string, title: string, sections: {num: string, title: string, depth: number}[]}[]} */
function readDocuments() {
  const docs = [];
  for (const name of readdirSync(specDir)) {
    const match = DOC_RE.exec(name);
    if (!match) continue;
    const [, num, slug] = match;
    const text = readFileSync(join(specDir, name), "utf8");
    const firstLine = text.split("\n", 1)[0].replace(/^#\s*/, "");
    const title = firstLine.replace(new RegExp(`^${num}\\s*[—-]\\s*`), "").trim();
    const sections = [];
    let inFence = false;
    for (const line of text.split("\n")) {
      if (/^\s*```/.test(line)) {
        inFence = !inFence;
        continue;
      }
      if (inFence) continue;
      const heading = HEADING_RE.exec(line);
      if (!heading) continue;
      const depth = heading[1].length; // 2 = section, 3 = subsection
      sections.push({ num: heading[2], title: heading[3], depth });
    }
    docs.push({ num, slug, title, sections });
  }
  return docs.sort((a, b) => a.num.localeCompare(b.num));
}

function render(docs) {
  const out = [];
  out.push("# Spec index");
  out.push("");
  out.push(
    "Generated from the `##` and `###` headings of every document by `scripts/gen-index.mjs`.",
  );
  out.push("Do not edit by hand: run `node scripts/gen-index.mjs` after changing a heading.");
  out.push("");
  out.push(
    "Start with [README](README.md) (parity contract, non-negotiable decisions) and [AUDIT](AUDIT.md) (open spec debt).",
  );
  out.push("");
  for (const doc of docs) {
    out.push(`## ${doc.num} — ${doc.title}`);
    out.push("");
    if (doc.sections.length === 0) {
      out.push("_No level-2 sections._");
      out.push("");
      continue;
    }
    out.push("| Section | Title |");
    out.push("|---|---|");
    for (const section of doc.sections) {
      const indent = section.depth === 3 ? "&nbsp;&nbsp;&nbsp;&nbsp;" : "";
      out.push(`| ${indent}§${section.num} | ${section.title} |`);
    }
    out.push("");
  }
  out.push("## Other files");
  out.push("");
  out.push("| File | What |");
  out.push("|---|---|");
  out.push("| [README](README.md) | Parity contract and non-negotiable decisions |");
  out.push("| [AUDIT](AUDIT.md) | Audit findings and the TASK-002 changelog |");
  out.push("| `templates/` | Operating-file templates copied into new repositories |");
  out.push("");
  return out.join("\n");
}

const rendered = render(readDocuments());

if (process.argv.includes("--check")) {
  let current = "";
  try {
    current = readFileSync(target, "utf8");
  } catch {
    console.error("docs/spec/INDEX.md is missing. Run: node scripts/gen-index.mjs");
    process.exit(1);
  }
  if (current !== rendered) {
    console.error("docs/spec/INDEX.md is stale. Run: node scripts/gen-index.mjs");
    process.exit(1);
  }
  console.log("docs/spec/INDEX.md is up to date.");
} else {
  writeFileSync(target, rendered);
  console.log(`Wrote ${target}`);
}
