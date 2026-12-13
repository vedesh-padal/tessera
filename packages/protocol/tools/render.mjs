// Renders the schemars JSON Schema into TypeScript types.
//
// shortcut: handles the schemars subset only; switch to json-schema-to-typescript
// when allOf or recursive $ref appears.

/** Keywords this renderer acts on. */
export const HANDLED = new Set([
  "$defs",
  "$ref",
  "type",
  "properties",
  "required",
  "items",
  "anyOf",
  "oneOf",
  "prefixItems",
  "const",
  "enum",
  "additionalProperties",
]);

/** Annotations that carry no type information. */
export const IGNORED = new Set([
  "$schema",
  "title",
  "description",
  "default",
  "format",
  "minimum",
  "maximum",
  "minItems",
  "maxItems",
  "examples",
  "deprecated",
  "readOnly",
  "writeOnly",
  "x-protocol-version",
]);

const IDENTIFIER = /^[A-Za-z_$][A-Za-z0-9_$]*$/;

/**
 * Every schema keyword used by the document, excluding property and definition
 * names. Used by the coverage test so "throws on unknown" is demonstrated.
 */
export function collectKeywords(node, path = "", found = new Set()) {
  if (Array.isArray(node)) {
    node.forEach((value, index) => collectKeywords(value, `${path}/${index}`, found));
    return found;
  }
  if (node === null || typeof node !== "object") {
    return found;
  }
  for (const [key, value] of Object.entries(node)) {
    if (path.endsWith("/properties") || path.endsWith("/$defs")) {
      collectKeywords(value, `${path}/${key}`, found);
      continue;
    }
    found.add(key);
    if (HANDLED.has(key)) {
      collectKeywords(value, `${path}/${key}`, found);
    }
  }
  return found;
}

function assertKnownKeywords(node, path) {
  if (Array.isArray(node)) {
    node.forEach((value, index) => assertKnownKeywords(value, `${path}/${index}`));
    return;
  }
  if (node === null || typeof node !== "object") {
    return;
  }
  for (const [key, value] of Object.entries(node)) {
    if (path.endsWith("/properties") || path.endsWith("/$defs")) {
      assertKnownKeywords(value, `${path}/${key}`);
      continue;
    }
    if (!HANDLED.has(key) && !IGNORED.has(key)) {
      throw new Error(`unsupported JSON Schema keyword "${key}" at ${path || "$"}`);
    }
    if (HANDLED.has(key)) {
      assertKnownKeywords(value, `${path}/${key}`);
    }
  }
}

function quoteName(name) {
  return IDENTIFIER.test(name) ? name : JSON.stringify(name);
}

function refName(reference) {
  const match = /^#\/(?:\$defs|definitions)\/(.+)$/.exec(reference);
  if (!match) {
    throw new Error(`unsupported $ref "${reference}"`);
  }
  return match[1];
}

function union(types) {
  const unique = [...new Set(types)];
  return unique.length === 1 ? unique[0] : unique.join(" | ");
}

function needsParens(type) {
  return type.includes(" | ");
}

function membersOf(node, path) {
  const required = new Set(node.required ?? []);
  return Object.keys(node.properties)
    .sort()
    .map((name) => {
      const optional = required.has(name) ? "" : "?";
      return `  ${quoteName(name)}${optional}: ${typeOf(node.properties[name], `${path}/properties/${name}`)};`;
    })
    .join("\n");
}

function objectType(node, path) {
  if (node.properties) {
    return `{\n${membersOf(node, path)}\n}`;
  }
  const additional = node.additionalProperties;
  if (additional === false) {
    return "Record<string, never>";
  }
  if (additional && typeof additional === "object") {
    return `Record<string, ${typeOf(additional, `${path}/additionalProperties`)}>`;
  }
  if (additional === true) {
    return "Record<string, unknown>";
  }
  return "Record<string, never>";
}

function typeOf(node, path) {
  if (node === true || node === undefined) {
    return "unknown";
  }
  if (node === false) {
    return "never";
  }
  if (typeof node !== "object") {
    throw new Error(`unsupported schema at ${path || "$"}`);
  }
  if (node.$ref) {
    return refName(node.$ref);
  }
  if (node.anyOf) {
    return union(node.anyOf.map((member, index) => typeOf(member, `${path}/anyOf/${index}`)));
  }
  if (node.oneOf) {
    return union(node.oneOf.map((member, index) => typeOf(member, `${path}/oneOf/${index}`)));
  }
  if (node.const !== undefined) {
    return JSON.stringify(node.const);
  }
  if (node.prefixItems) {
    const items = node.prefixItems.map((item, index) =>
      typeOf(item, `${path}/prefixItems/${index}`),
    );
    return `[${items.join(", ")}]`;
  }
  if (node.enum) {
    return union(node.enum.map((value) => JSON.stringify(value)));
  }
  if (Array.isArray(node.type)) {
    return union(node.type.map((type) => typeOf({ ...node, type }, path)));
  }
  switch (node.type) {
    case "null":
      return "null";
    case "string":
      return "string";
    case "integer":
    case "number":
      return "number";
    case "boolean":
      return "boolean";
    case "object":
      return objectType(node, path);
    case "array": {
      const item = typeOf(node.items, `${path}/items`);
      return needsParens(item) ? `(${item})[]` : `${item}[]`;
    }
    case undefined:
      return "unknown";
    default:
      throw new Error(`unsupported type "${node.type}" at ${path || "$"}`);
  }
}

/** Renders the committed schema document into `src/index.ts`. */
export function renderTypeScript(schema) {
  assertKnownKeywords(schema, "");

  const version = schema["x-protocol-version"];
  if (!Number.isInteger(version)) {
    throw new Error("schema has no integer x-protocol-version");
  }
  const definitions = schema.$defs ?? {};

  const blocks = Object.keys(definitions)
    .sort()
    .map((name) => {
      const definition = definitions[name];
      if (definition.type === "object" && !definition.additionalProperties) {
        const members = definition.properties
          ? membersOf(definition, `$defs/${name}`)
          : "";
        return members
          ? `export interface ${name} {\n${members}\n}`
          : `export interface ${name} {}`;
      }
      return `export type ${name} = ${typeOf(definition, `$defs/${name}`)};`;
    });

  return [
    "// Generated by packages/protocol/tools/render.mjs from schema.json. Do not edit by hand.",
    "// shortcut: no zod validators yet, add when a payload from outside the engine",
    "// (overlay file, CLI, MCP) is parsed field-by-field; see 02 §7.1.",
    '// Source: crates/tess-protocol (schemars, feature "schema").',
    "",
    `export const PROTOCOL_VERSION = ${version};`,
    "",
    blocks.join("\n\n"),
    "",
  ].join("\n");
}
