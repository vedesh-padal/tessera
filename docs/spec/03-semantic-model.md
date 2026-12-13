# 03 — Semantic model and language adapters

The semantic model is the product’s ground truth. If a block or wire cannot be derived from source and represented here, it does not appear on the map.

This document specifies:

- the universal abstraction model,
- node and edge vocabulary,
- identity and range rules,
- per-language adapters,
- the indexing and resolution pipeline,
- precision tiers and how they surface,
- incremental updates and metrics,
- the concrete schemas shared by Rust and TypeScript.

---

## 1. Universal abstraction model

### 1.1 The hierarchy

Every repository is modeled as a containment tree plus a reference graph:

```
Workspace
└── Package / Crate
    └── Directory
        └── File
            └── Module / Namespace
                └── Type (class / struct / interface / trait / enum)
                    ├── Field / Property / Variant
                    └── Method / Constructor
                └── Function
```

Containment is spatial nesting on the map. References are wires. The same construct can be a container for some children and a leaf at another altitude. The model is language-neutral; adapters map language syntax into this vocabulary.

### 1.2 Modeling rules

1. **Constructs, not lines.** Nodes represent named or structurally meaningful constructs. Arbitrary statements, expressions and local variables are not nodes by default. (An optional “deep” mode may index locals for Code LOD, but it is off in v1.)
2. **One node per declared symbol.** A function declaration is one node regardless of overloads; overloads become sibling nodes distinguished by signature hash. A Rust `impl` block is not a separate visual node unless it contains methods; methods are parented to the type.
3. **Containment is not a wire.** `file contains function` is expressed by geometry. A `contains` edge exists internally for queries but is not rendered as a wire by default.
4. **Every reference has evidence.** An edge that claims `A calls B` must know the call-site range in `A` and the resolved declaration of `B`. If resolution fails, the edge is either omitted or explicitly marked `unresolved` and hidden by default.
5. **Aggregates are derived, never stored as facts.** Package→package ribbons, file→file import counts and LOD edge bundles are computed from base edges for a revision. They carry `aggregate: true` and are recomputed when the base changes.
6. **External code is a boundary.** Third-party packages are `external_package` nodes with versions and dependency edges. Their internals are never indexed in v1; there is no setting to opt in. Vendored source is still a boundary node, not a subtree.
7. **No AI-authored nodes or edges.** AI output is stored in an overlay store, keyed by IDs that already exist. It cannot extend the vocabulary or the graph.

---

## 2. Node vocabulary

### 2.1 Kinds

| `kind` | Meaning | Render level | Examples |
|---|---|---|---|
| `workspace` | A workspace folder / repo root | Architecture | monorepo root |
| `package` | A package, crate, npm workspace, Python distribution | Architecture | `regex`, `@scope/ui` |
| `crate` | Rust crate (alias of package for Rust visuals) | Architecture | `ripgrep` |
| `directory` | Filesystem directory that contains indexed files | Architecture/Package | `src/parser/` |
| `file` | Source file | Package/Module | `src/literals.rs` |
| `module` | Language module/namespace | Module | Rust `mod`, TS `namespace`, Python package |
| `class` | Class | Module | TS/JS/Python class |
| `struct` | Struct/record | Module | Rust struct, Python dataclass |
| `interface` | Interface/protocol | Module | TS interface, Python Protocol |
| `trait` | Trait | Module | Rust trait |
| `enum` | Enum | Module | Rust/TS/Python enum |
| `union` | Union type | Module | Rust union, TS union alias (optional) |
| `variant` | Enum variant/case | Module/Code | Rust `Variant`, TS enum member |
| `type_alias` | Type alias / typedef | Module | Rust `type`, TS `type` |
| `function` | Free function | Module/Code | `fn parse()`, `def parse()` |
| `method` | Method / associated function | Module/Code | `impl Foo { fn bar() }` |
| `constructor` | Constructor / initializer | Module/Code | `new`, `__init__`, `impl Default` |
| `field` | Field / property / attribute | Module/Code | `pub name: String` |
| `constant` | Constant | Module/Code | `const MAX: usize` |
| `static` | Static / module-level mutable | Module/Code | Rust `static` |
| `macro` | Macro / macro_rules | Module/Code | `macro_rules!` |
| `decorator` | Decorator definition or applied decorator | Module/Code | Python decorator |
| `external_package` | Third-party dependency boundary | Architecture/Package | `serde`, `react`, `org.springframework`, `github.com/gin-gonic/gin` |

```ts
type NodeKind =
  | "workspace" | "package" | "crate" | "directory" | "file" | "module"
  | "class" | "struct" | "interface" | "trait" | "enum" | "union"
  | "variant" | "type_alias" | "function" | "method" | "constructor"
  | "field" | "constant" | "static" | "macro" | "decorator"
  | "external_package";
```

A test is **not** a kind: it is a `function` or `method` with `flags.isTest = true`, so filters, `tessera.map.showTests` (`08 §E`) and `tests` edges key off the flag rather than a parallel vocabulary.

This union is normative: `packages/protocol` generates it from the Rust enum, and `09 §4.1` / `09 §10` must stay exhaustive over it. Adding a kind is a four-file change (this table, this union, the design row, a golden fixture) — see `10 §4`.

Additional flags rather than kinds:

```ts
interface NodeFlags {
  isTest: boolean;
  isAsync: boolean;
  isStatic: boolean;
  isAbstract: boolean;
  isGeneric: boolean;
  isExternal: boolean;
  isGenerated: boolean;   // generated code, vendor, minified
  isEntrypoint: boolean;  // main, bin, CLI, HTTP route, test runner
  isDeprecated: boolean;
  isRecord: boolean;      // Java record, Python dataclass, Go struct used as a DTO
  isSealed: boolean;      // Java sealed class/interface
  isAnnotation: boolean;  // Java @interface
  isEmbedded: boolean;    // Go embedded field / promoted method
  isComponent: boolean;   // React component, UI-like entrypoint
  isDataclass: boolean;   // Python dataclass
}
```

Rationale: a test is still a function; a generated file is still a file. Flags let filters work without multiplying kinds.

### 2.2 Node fields

```ts
interface CodeNode {
  id: NodeId;                 // stable, content-independent (see §4)
  revision: Revision;         // graph revision that produced this record
  kind: NodeKind;
  name: string;               // unqualified display name
  qualifiedName: string;      // package::module::Type::method
  language: LanguageId;       // "rust" | "typescript" | "javascript" | "python" | "java" | "go"
  packageId: NodeId | null;
  parentId: NodeId | null;    // containment parent
  childrenCount: number;      // direct containment count
  file: string | null;        // workspace-relative POSIX path
  range: SourceRange | null;  // declaration range
  nameRange: SourceRange | null;
  bodyRange: SourceRange | null;
  signature: string | null;   // normalized one-line signature
  doc: string | null;         // doc comment, sanitized, size-capped
  visibility: Visibility;
  flags: NodeFlags;
  metrics: NodeMetrics;
  contentHash: string;        // hash of normalized declaration + body
  displayHash: string;        // hash of what Code LOD renders
  external: ExternalRef | null;
  unresolved: boolean;
}
```

`SourceRange` uses VS Code-compatible coordinates for the protocol:

```ts
interface Position { line: number; character: number; } // 0-based, UTF-16 columns
interface SourceRange { start: Position; end: Position; }
```

The engine keeps byte offsets internally and converts using a per-file line index. This avoids UTF-8/UTF-16 mismatches at the boundary.

### 2.3 Visibility

```ts
type Visibility =
  | "public"          // exported / pub
  | "crate"           // pub(crate), internal package scope
  | "module"          // module-private / file-private
  | "private"         // class/instance private
  | "protected"       // OO protected
  | "unknown";
```

Adapters map language semantics conservatively; when unsure, `unknown` rather than guessing `public`.

---

## 3. Edge vocabulary

### 3.1 Kinds

| `kind` | From → To | Evidence | Rendered |
|---|---|---|---|
| `contains` | parent → child | declaration range | No (geometry) |
| `declares` | file/module → declaration | declaration range | No |
| `imports` | file/module → file/module/external | import statement range | Yes |
| `exports` | file/module → declaration | export statement | Yes (low emphasis) |
| `re_exports` | file → file/symbol | export-from | Yes |
| `references` | construct → construct | reference expression range | Yes |
| `calls` | function/method → function/method | call expression range | Yes |
| `constructs` | function/method → type | `new`/literal/struct init range | Yes |
| `instantiates` | type/function → type | generic instantiation | Optional |
| `implements` | type → interface/trait | impl/declaration range | Yes, dashed |
| `extends` | type → type | inheritance clause | Yes, dashed |
| `composes` | type → type | field/parameter type | Optional |
| `reads` | function/method → field/static | read expression | Optional |
| `writes` | function/method → field/static | assignment expression | Optional |
| `returns` | function/method → type | return type | Optional |
| `parameter_type` | function/method → type | parameter annotation | Optional |
| `field_type` | field → type | field annotation | Optional |
| `annotates` | decorator → declaration | decorator usage | Optional |
| `tests` | test → construct | call/reference inside test | Dotted green |
| `depends_on` | package/workspace → package/external | manifest dependency | Architecture |
| `overrides` | method → method | override declaration | Optional |
| `calls_dynamic` | call site → possible target | type/name inference | Hidden by default, heuristic |

```ts
type EdgeKind =
  | "contains" | "declares" | "imports" | "exports" | "re_exports"
  | "references" | "calls" | "constructs" | "instantiates"
  | "implements" | "extends" | "composes"
  | "reads" | "writes" | "returns" | "parameter_type" | "field_type"
  | "annotates" | "tests" | "depends_on" | "overrides" | "calls_dynamic";
```

This union is normative and does not include an aggregate kind: rolled-up edges are `AggregateEdge` (`03 §9.4`), a render-layer type, not a base edge kind (`03 §3.3`).

Rendered edge kinds default:

- On at all levels: `imports`, `references`, `calls`, `implements`, `extends`, `depends_on`.
- On at Module/Code: `constructs`, `reads`, `writes`, `returns`, `parameter_type`, `field_type`, `tests`.
- Off by default: `contains`, `declares`, `instantiates`, `annotates`, `overrides`, `calls_dynamic`.
- All kinds are filterable.

### 3.2 Edge fields

```ts
interface CodeEdge {
  id: EdgeId;                  // stable for the pair + kind + evidence hash
  revision: Revision;
  kind: EdgeKind;
  from: NodeId;
  to: NodeId;
  evidence: Evidence[];        // one or more source ranges
  confidence: Confidence;
  source: EdgeSource;          // parser | import-resolver | lsp | scip | heuristic
  count: number;               // occurrences represented by this edge
  aggregate: boolean;
  dynamic: boolean;            // dispatch not statically resolved
  external: boolean;           // crosses into an external package
  label: string | null;        // e.g., imported symbol name
}
```

`Evidence`:

```ts
interface Evidence {
  file: string;
  range: SourceRange;
  snippetHash: string;         // detects drift without storing source
  relation: "call" | "reference" | "import" | "impl" | "type" | "write" | "manifest";
}
```

A single `calls` edge between two functions aggregates multiple call sites (bounded: store up to 32 evidence ranges, then keep a count and a representative range). This keeps the graph small while preserving “show evidence.”

### 3.3 Precision tiers

| `confidence` | Meaning | Typical source | UI |
|---|---|---|---|
| `exact` | Language server or SCIP resolved the symbol | LSP/SCIP | Solid 1.5 px; no badge |
| `resolved` | Import/module resolution plus syntactic binding | Import resolver | Solid 1.0 px; no badge |
| `syntactic` | Tree-sitter query matched a call/reference shape; target resolved by name/scope | Parser | Dashed 8/3; “syntactic” badge in inspector |
| `heuristic` | Name/type similarity, dynamic dispatch, macro expansion guess | Heuristic | Dotted, 60% alpha; shown only if “show heuristic” is on |

```ts
type Confidence = "exact" | "resolved" | "syntactic" | "heuristic";
```

Aggregates are not a confidence tier. An aggregate is a derived render-layer edge (`03 §1`, principle 5), carries `aggregate: true` on `CodeEdge`, and is never persisted (`03 §10`, invariant 9). It has the shape `AggregateEdge` in the type index (`03 §9.4`).

The map’s promise — “every wire is a reference that actually exists” — is upheld by hiding `heuristic` edges by default. The inspector can reveal them, labeled “possible,” and the settings can turn them on globally for research.

### 3.4 Unresolved references

If a call/reference expression cannot be bound:

- It is not rendered as a wire.
- It is recorded in the file’s `unresolved` diagnostics with the range, kind and a reason (`no-import`, `dynamic`, `macro`, `parse-error`).
- The Index view shows counts; clicking lists them.
- A “Show unresolved” filter draws small hollow arrow stubs that terminate at a dashed boundary, clearly not attached to a construct.

This is important: a missing wire is honest; a guessed wire is not.

---

## 4. Identity and stability

### 4.1 Node ID

```text
uid = blake3(
  language || 0x1f ||
  packageKey || 0x1f ||
  qualifiedName || 0x1f ||
  kind || 0x1f ||
  disambiguator
)[0..16]  // 128-bit, base32 Crockford
```

- `packageKey` is the package’s stable key (manifest path + package name), not its display path.
- `qualifiedName` uses the language’s canonical separator but is normalized to `::` in the key.
- `disambiguator` is:
  - `""` for unique symbols,
  - signature hash for overloads,
  - ordinal for anonymous/duplicate constructs (rare; e.g., two `impl` blocks for the same type keep methods distinct by name+signature).
- IDs do **not** include line numbers, file paths, or body content, so moving a function or editing its body does not change its identity.
- Renaming a symbol changes its ID. Diff matching handles this with a similarity pass (§05).

### 4.2 Edge ID

```text
eid = blake3(fromId || toId || kind || firstEvidenceSnippetHash)[0..12]
```

Edges are recomputed on every affected revision; IDs are stable as long as the endpoints and first evidence site are stable.

### 4.3 Revision

- A `Revision` is a monotonically increasing 64-bit integer plus a content hash of the workspace file set.
- Every node/edge record carries the revision that produced it.
- Snapshots for diff are immutable `(revision, graph)` pairs.

### 4.4 Why not content-addressed node IDs?

Content addressing would change IDs on every edit, destroying spatial memory and diff continuity. The chosen scheme makes identity **declaration-based**, with a separate `contentHash` for change detection. The trade-off is handled rename detection in the diff engine.

---

## 5. Language adapters

Each adapter implements a common trait:

```rust
pub trait LanguageAdapter: Send + Sync {
    fn id(&self) -> LanguageId;
    fn extensions(&self) -> &'static [&'static str];
    fn detect_packages(&self, ctx: &WorkspaceCtx) -> Vec<PackageInfo>;
    fn parse_file(&self, file: &SourceFile, ctx: &ParseCtx) -> ParseResult;
    fn resolve(&self, graph: &mut GraphBuilder, ctx: &ResolveCtx) -> ResolveStats;
    fn queries(&self) -> &'static Queries;
}
```

`ParseResult` contains definitions, imports, references/calls, type relationships and unresolved constructs with ranges. The adapter never assigns final IDs; the graph builder does, using the canonical qualified name and kind.

### 5.1 Rust

**Packages**

- Discover `Cargo.toml`; run `cargo metadata --no-deps --format-version 1` (with a timeout, no network) to get workspace members, crate names, targets, edition and dependencies.
- Targets: `lib`, `bin`, `example`, `test`, `bench`. Mark entrypoints (`main`, `#[test]`, benches).
- Workspace inheritance (`workspace = true`) is resolved from the root manifest.

**Files and modules**

- `.rs` files. Module tree from `mod foo;` / `mod foo { ... }`; `mod.rs`, `lib.rs`, `main.rs`, `bin/*.rs` roots.
- Inline modules become `module` nodes with ranges; their children are parented to them.
- `#[path = "..."]` is honored.

**Declarations**

| Syntax | Node |
|---|---|
| `struct S` | `struct` |
| `enum E` + variants | `enum` + `variant` |
| `union U` | `union` |
| `trait T` | `trait` |
| `impl T for S` | methods parented to `S`; `implements` edge `S → T` |
| `impl S` | methods/assoc fns parented to `S` |
| `fn f` | `function` |
| `fn f` in `impl` | `method`; `Self` return or `-> Self` constructor heuristic |
| `const C` | `constant` |
| `static S` | `static` |
| `type T = ...` | `type_alias` |
| `macro_rules! m` | `macro` |
| `pub`, `pub(crate)`, `pub(super)`, `pub(in path)` | visibility mapping |
| `#[test]`, `#[cfg(test)]` | `isTest` flag |

**References and calls**

- Tree-sitter query for `call_expression`, `method_call_expression`, `macro_invocation`, `field_expression`, `struct_expression`, `use_declaration`, `type_identifier`.
- Name resolution:
  - `crate::`, `self::`, `super::`, `use` aliases, `extern crate`.
  - `cargo metadata` dependency names for external boundaries.
  - Trait method calls: attempt rust-analyzer/SCIP; otherwise mark `calls_dynamic` heuristic.
  - Macro calls: the invocation is a `calls` edge to the macro node when resolvable; expansion is not indexed in v1. Mark `macro` unresolved diagnostics.
- `impl` method call resolution uses the receiver type when inferable from the signature; otherwise heuristic.

**Imports**

- `use` trees → `imports` edges to module/file/type nodes, with the imported names as labels.
- Glob imports (`use x::*`) create a file-level import edge and a `glob` flag; symbol-level edges are omitted unless enrichment resolves them.
- Re-exports (`pub use`) → `re_exports`.

**Special cases**

- `include!`, generated code (`OUT_DIR`) is marked `isGenerated`; if not on disk, it is skipped with a diagnostic.
- Conditional compilation: parse all `cfg` branches; mark nodes with `cfg` attributes; no evaluation. This avoids missing platform-specific code.
- `async fn` → `isAsync`; `unsafe fn` → flag (optional).

### 5.2 TypeScript and JavaScript

**Packages**

- Discover `package.json` (including `workspaces`), `tsconfig.json`/`jsconfig.json`, `pnpm-workspace.yaml`, `lerna.json`, `nx.json`.
- Package name, entry points (`exports`, `main`, `module`, `types`), dependencies/devDependencies/peerDependencies.
- Resolve `tsconfig` `paths`, `baseUrl`, project references; monorepo package boundaries.

**Files and modules**

- `.ts`, `.tsx`, `.js`, `.jsx`, `.mjs`, `.cjs`, `.mts`, `.cts`.
- ESM/CJS imports and re-exports; dynamic `import()` creates a `references`/`imports` edge with `dynamic: true`.
- Declaration files (`.d.ts`) are indexed as `external`/ambient unless inside the workspace.

**Declarations**

| Syntax | Node |
|---|---|
| `class C` | `class` |
| `interface I` | `interface` |
| `type T =` | `type_alias` |
| `enum E` + members | `enum` + `variant` |
| `namespace N` / `module N` | `module` |
| `function f` | `function` |
| method / accessor | `method` / `field` |
| property declaration | `field` |
| `const` / `let` at module scope | `constant` (const) / `static` (let) |
| arrow function assigned to const | `function` (if module-level) |
| React component (function/class returning JSX) | `function`/`class` with `isComponent` flag |
| decorators | `decorator` + `annotates` edge |
| `abstract` | `isAbstract` |
| `private/#field/protected` | visibility |
| `export` | `public` + `exports` edge |

**References and calls**

- Tree-sitter queries for `call_expression`, `new_expression`, `member_expression`, `identifier`, `import_statement`, `export_statement`, `jsx_element`/`jsx_self_closing_element`, `type_identifier`.
- Module resolution: tsconfig paths, Node resolution (node_modules), workspace package names, index files, extensions.
- Type-only imports (`import type`) are marked; still edges, lower emphasis.
- JSX component usage creates a `references` edge from the containing function/component to the component declaration when resolvable.
- Dynamic property access and `any` are heuristic; do not draw by default.

**Enrichment**

- tsserver/`typescript-language-server` supplies exact references, implementations, call hierarchy and rename-correlation. Batch enrichment uses `findReferences` per symbol on a budget; prioritize public/exported and high-fan-in symbols.
- SCIP TypeScript index, if available, is preferred for a whole-repo exact pass.

### 5.3 Python

**Packages**

- Discover `pyproject.toml` (PEP 621, Poetry, Hatch), `setup.py`, `setup.cfg`, `requirements*.txt`, `Pipfile`, `poetry.lock`, `uv.lock`.
- Package roots from `src/` layout or top-level packages; namespace packages (PEP 420) supported.
- Virtualenv/interpreter resolution from VS Code’s selected interpreter; fall back to `python3`.

**Files and modules**

- `.py`, `.pyi` (stubs). `__init__.py` marks a package; a directory with no `__init__.py` may still be a namespace package.
- Imports: `import x`, `from x import y`, relative imports, `__all__` exports, conditional imports under `if TYPE_CHECKING`.

**Declarations**

| Syntax | Node |
|---|---|
| `class C` | `class` |
| `@dataclass class C` | `class` with `isDataclass` |
| `def f` at module scope | `function` |
| `def m(self, ...)` in class | `method` |
| `__init__` | `constructor` |
| class-level assignment | `field` |
| module-level `UPPER = ...` | `constant` |
| module-level other assignment | `static` |
| `TypeAlias` / `type X =` | `type_alias` |
| decorator def/use | `decorator` + `annotates` |
| `async def` | `isAsync` |
| `@property` | `field` (property) |
| `@pytest.fixture`, `def test_*` | `isTest` / fixture flag |
| `Protocol`, `ABC` bases | `interface`/abstract flags |

**References and calls**

- Tree-sitter queries for `call`, `attribute`, `identifier`, `import_statement`, `import_from_statement`, `decorated_definition`, `class_definition`, `function_definition`.
- Resolution: module path from package roots, `__init__.py` re-exports, `sys.path`, installed distributions from the interpreter, relative import levels.
- Dynamic typing: infer receiver type from annotations, constructor assignments (`self.x = X()`), and return annotations; otherwise `calls_dynamic` heuristic.
- Decorators: application creates `annotates`; the decorated function remains the node.
- `__all__` controls export edges.

**Enrichment**

- Pyright or pylsp LSP for exact references/implementations; SCIP Python if available.
- Type stubs (`.pyi`) take precedence for external packages.

### 5.4 Java

Java is a first-class v1 adapter, not a “coming soon” language. It targets Maven and Gradle multi-module repositories, including records, sealed hierarchies, annotations, JPMS modules and JUnit tests.

**Packages and build units**

- Discover `pom.xml` (including `<parent>`, `<modules>`, `<properties>`, `<dependencyManagement>`), `build.gradle`/`build.gradle.kts`, `settings.gradle`/`settings.gradle.kts`, `gradle/libs.versions.toml`, and `module-info.java`.
- Model a **build module** (Maven artifact / Gradle subproject) as a `package` node. Its coordinate is `groupId:artifactId:version` (Maven) or `group:name` (Gradle).
- Model a **Java package** (`package com.example.foo;`) as a `module` namespace node. Files and types are parented to it; the map groups them spatially by package.
- Source roots: `src/main/java`, `src/test/java`, custom Gradle source sets (`sourceSets`), generated source roots (`target/generated-sources`, `build/generated/sources`). Generated roots are marked `isGenerated` and indexed only if they exist on disk.
- Dependencies: `compile`, `runtime`, `provided`, `test`, `implementation`, `api`, `compileOnly`, `runtimeOnly`, `testImplementation`, version catalogs, BOMs. External JARs are `external_package` boundaries; their internals are not indexed in v1.
- Multi-module builds: module-to-module dependencies become `depends_on` edges; sibling source sets resolve without requiring a full build.
- Build tools are **not executed** during indexing. Manifests, source roots and local caches are parsed directly. An optional, explicit “Resolve with Maven/Gradle” action may run `mvn -o dependency:list` or `gradle -o dependencies` with a timeout and no network; it is never part of the default index.

**Files and modules**

- `.java`; `package-info.java` creates/annotates the package module; `module-info.java` creates a JPMS module node with `requires`, `exports`, `opens`, `uses`, `provides` edges.
- Nested and inner classes are child `class` nodes; anonymous classes are not nodes (they are code).
- One public top-level type per file is the convention but not a rule; multiple top-level types are supported.
- `src/test/java` files and JUnit/TestNG annotations set `isTest`; test source sets are visually grouped but not hidden by default.

**Declarations**

| Syntax | Node |
|---|---|
| `class C` | `class` |
| `record R(...)` | `class` + `isRecord`; components become `field`s |
| `interface I` | `interface` |
| `@interface A` | `interface` + `isAnnotation` |
| `enum E` + constants | `enum` + `variant` per constant |
| `sealed class/interface ... permits` | flag `isSealed`; `permits` becomes `extends`/`implements` edges with label `permits` |
| `extends` / `implements` | `extends` / `implements` edges |
| field declaration | `field` |
| method | `method` |
| constructor | `constructor` |
| static/instance initializer | `static` (static block) or skipped |
| nested type | child node of the enclosing type |
| `public` / `protected` / package-private / `private` | visibility mapping |
| generic type/method parameters | `isGeneric` |
| annotation use | `annotates` edge from declaration to annotation type |
| `@Test`, `@ParameterizedTest`, `@TestFactory` | `isTest` |
| `@Deprecated` | `isDeprecated` |
| Lombok (`@Getter`, `@Builder`, …) | flag/diagnostic only; do **not** invent generated members |

Rules:

- Overloaded methods are distinct nodes, disambiguated by signature hash. The map shows one chip per overload at Module LOD, with a count; expanding shows each overload.
- Enum constants are `variant` nodes with the enum as parent; enum bodies (methods/fields) are children of the enum.
- Record components are fields, and the canonical constructor is a `constructor` node.
- Annotation types are interfaces for graph purposes but render with the annotation glyph.
- `permits` is not a separate edge kind; it is an `extends`/`implements` edge with `label: "permits"` so the vocabulary stays stable.

**References and calls**

- Tree-sitter queries for `import_declaration`, `method_invocation`, `object_creation_expression`, `field_access`, `identifier`, `type_identifier`, `method_reference`, `lambda_expression`, `annotation`, `class_declaration`, `interface_declaration`, `record_declaration`, `enum_declaration`, `module_declaration`.
- Import resolution:
  - Single-type (`import a.b.C`), on-demand (`import a.b.*`), static (`import static a.b.C.m`), and fully qualified names.
  - Same-package resolution; implicit `java.lang`; nested type names (`Outer.Inner`).
  - Classpath/module path from the build model; local modules and source sets first, then external JARs as boundaries.
  - On-demand imports create a module-level import edge; symbol-level edges are added only when the symbol is uniquely resolvable.
- Call binding:
  - Receiver type inference from variable declarations, fields, parameters, return types, `new`, casts, and `var` initializers.
  - Overload resolution by arity and argument type compatibility; when ambiguous, bind to the best candidate and mark `syntactic`; when unresolved, `calls_dynamic`.
  - `this`/`super`, static calls, constructors, method references (`Type::method`, `obj::method`) and lambdas.
  - Generic erasure is respected; type-parameter bounds are used for method lookup.
  - Reflection, `Method.invoke`, dynamic proxies and service loaders are heuristic and hidden by default.
- Inheritance:
  - `extends` for classes, `implements` for interfaces, `permits` edges for sealed hierarchies.
  - `@Override` and signature matching create `overrides` edges (optional edge kind).
  - Interface default/static methods resolve like methods, with the declaring interface as target.

**Enrichment**

- Eclipse JDT Language Server (`jdtls`) or the VS Code Java extension’s language server for exact references, implementations, call hierarchy and type hierarchy. Batch enrichment uses a budget and prioritizes public/exported and high-fan-in symbols.
- SCIP Java index, if available, is preferred for a whole-repo exact pass.
- Lombok: if `jdtls` is configured with Lombok support, generated members may appear via the language server; the tree-sitter layer never invents them. Without support, show a Lombok diagnostic and keep the source-declared graph.
- Annotation processors: generated sources on disk are indexed; in-memory generated code is not.

**Special cases**

- JPMS: `module-info.java` `requires`/`exports`/`opens`/`uses`/`provides` map to `depends_on`/`exports`/`references` edges. Automatic modules are external boundaries.
- Multi-release JARs and Android are out of scope for v1; mark as unsupported diagnostics rather than mis-modeling.
- Kotlin/Scala interop: files are not indexed; references from Java to Kotlin are unresolved boundaries in v1.
- Generated code: protobuf, MapStruct, Dagger, OpenAPI generators are indexed from disk when present; generation is never run.
- Test frameworks: JUnit 4/5, TestNG, Spock (Groovy out of scope). Test methods are functions with `isTest`.

### 5.5 Go

Go is a first-class v1 adapter. It targets single and multi-module repositories, workspaces (`go.work`), generics, interfaces, embedding, build tags and tests.

**Packages and modules**

- Discover `go.mod` (module path, `go` directive, `require`, `replace`, `exclude`, `retract`), `go.work` (`use` directives), `go.sum`, and `vendor/modules.txt`.
- Model a **Go module** (`module github.com/acme/app`) as a `package` node (build boundary). Model a **Go package** (one directory) as a `module` namespace node. Files and declarations are parented to the package directory.
- Module path + package path form the import identity: `github.com/acme/app/internal/store`.
- `internal/` packages are marked `internal`; imports from outside the allowed parent are flagged as boundary violations (a diagnostic, not an error).
- `vendor/` is respected when `-mod=vendor` semantics apply; vendored packages are external boundaries unless the user opts into indexing vendor internals.
- Standard library packages (`net/http`, `encoding/json`, …) are external packages grouped under a `std` boundary; they are not indexed.
- `replace` directives are honored for local paths; remote replacements remain external.
- Build tools are not executed. An optional, explicit `go list -json -e ./...` may be run **offline** (no module downloads) to refine package/file mapping; it is not part of the default index.

**Files and modules**

- `.go`; `_test.go`; build-constrained files (`//go:build`, `// +build`).
- Generated files (`// Code generated ... DO NOT EDIT.`) are marked `isGenerated`.
- cgo files (`import "C"`) are indexed as Go, with the C side as an external boundary; the C code is not parsed.
- Files with conflicting package clauses (build-tag variants) are parsed; the active package is inferred from tags when possible, otherwise the first deterministic clause wins with a diagnostic.

**Declarations**

| Syntax | Node |
|---|---|
| `package p` | `module` (namespace) per directory |
| `type S struct { ... }` | `struct` |
| `type I interface { ... }` | `interface` |
| `type A = B` | `type_alias` |
| `type T U` (defined type) | `type_alias` with `underlying: U` |
| struct field | `field` |
| embedded field (`T`, `*T`, `pkg.T`) | `field` + `isEmbedded`; `composes` edge |
| interface method | `method` (abstract) |
| `func F(...)` | `function` |
| `func (r T) M(...)` / `func (r *T) M(...)` | `method` parented to `T` |
| `const` / `var` block | `constant` / `static` per name |
| `iota` constants | `constant` with value hint |
| generic type/function parameters | `isGeneric` |
| `func init()` / `func main()` | `isEntrypoint` |
| `TestX`, `BenchmarkX`, `FuzzX`, `ExampleX` in `_test.go` | `isTest` |
| `//go:generate` | diagnostic/metadata; never executed |

Rules:

- Methods can be declared in any file of the same package; parent them to the receiver type even when the type is declared in another file.
- Pointer and value receivers both parent to the same type; the signature records the receiver form.
- Embedded fields and promoted methods create `composes` edges; promoted method calls resolve to the embedded type when unambiguous, otherwise `calls_dynamic`.
- Interface method sets are computed for local interfaces; a concrete type gets an `implements` edge when its method set covers the interface.
- Constants declared with `iota` are individual `constant` nodes with the ordinal in the signature.

**References and calls**

- Tree-sitter queries for `import_declaration`, `call_expression`, `selector_expression`, `identifier`, `type_identifier`, `composite_literal`, `func_literal`, `method_elem`, `field_declaration`.
- Import resolution:
  - Module path + package path; import aliases; dot imports; blank imports (`_ "pkg"` for side effects) create an import edge with `sideEffect: true`.
  - Standard library vs module vs vendored vs workspace package.
  - `go.work` `use` directives allow cross-module local resolution.
- Call binding:
  - Package-qualified selectors (`pkg.Fn`), receiver methods (`x.M()`), interface method calls, function values and closures.
  - Receiver type inference from declarations, parameters, return types, composite literals and assignments; when ambiguous, mark `calls_dynamic`.
  - Generics: instantiated calls bind to the generic declaration; type arguments are recorded but not expanded into separate nodes.
  - `go:linkname` and reflection are heuristic and hidden.
- Interface satisfaction:
  - For local types/interfaces, compare method sets (name + signature, pointer receiver rules). Add `implements` edges with `confidence: syntactic` or `exact` if gopls confirms.
  - For external interfaces, rely on enrichment; otherwise do not draw a guessed edge.
  - Empty interface (`any`) does not create an `implements` edge to every type.
- Embedding:
  - `composes` edge from the embedding type to the embedded type; promoted fields/methods are not duplicated as nodes.
  - Method promotion resolution walks the embedding graph with a depth cap (default 4) and detects ambiguity.

**Enrichment**

- `gopls` LSP for exact references, implementations, call hierarchy and type information.
- SCIP Go index, if available, is preferred for a whole-repo exact pass.
- Optional `go list -json -e ./...` in offline mode for package metadata; never `go mod download`, `go generate`, `go build`, or `go test` as part of indexing.

**Special cases**

- Build tags: parse all files; mark `buildTags`; the map shows all variants and flags mutually exclusive files. No tag evaluation beyond a best-effort active set.
- `internal/` visibility is modeled as a diagnostic boundary, not by hiding nodes.
- Test-only packages (`package foo_test`) are separate module namespaces linked by `tests` edges.
- Generated protobuf/gRPC code is indexed from disk and marked `isGenerated`; the `.proto` file is a `file` node with `references` edges where resolvable.
- cgo: Go declarations are indexed; C symbols are external; no C parsing.
- `unsafe` and assembly (`.s`) are boundaries; no assembly parsing in v1.

### 5.6 Cross-language projects

- Each adapter indexes its files independently. Cross-language edges are created only when there is a real, discoverable bridge:
  - FFI declarations (Rust `extern "C"`, `pyo3`, `napi`, `wasm-bindgen`, Java JNI, Go cgo) — v1.1 heuristic/explicit.
  - Generated bindings checked into the repo and referenced by both sides (protobuf/gRPC, OpenAPI, Thrift).
  - Shared schema files — modeled as `file` nodes with `references` from both sides if resolvable.
- By default, language islands are visually grouped by package, not falsely wired together. A Java service calling a Go service over HTTP is two islands plus an external boundary, not a guessed call edge.
- The map’s universal vocabulary still applies; a Python class, a Java record, a Go struct and a Rust struct read as the same shape.

---

## 6. Indexing pipeline

### 6.1 Stages

| # | Stage | Input | Output | Parallelism |
|---|---|---|---|---|
| 1 | Discover | Workspace roots, settings, `.gitignore`, `.ignore` | File list with language, size, hash | Parallel walk |
| 2 | Detect packages | Manifests | Package graph, roots, external deps | Parallel per manifest |
| 3 | Parse | Source files | Raw defs/imports/refs/calls + diagnostics | Rayon, per file |
| 4 | Build symbols | Parse results | Per-file symbol tables, qualified names | Parallel |
| 5 | Resolve imports | Symbol tables, package graph | Module/file edges, import bindings | Parallel then fixpoint |
| 6 | Resolve references | Bindings, scopes | `calls`/`references` edges | Parallel per file |
| 7 | Enrich | LSP/SCIP indexes | Exact edges, implementations, call hierarchy | Background, budgeted |
| 8 | Assemble | All edges | Deduplicated graph, IDs, evidence | Single-thread merge |
| 9 | Metrics | Graph | fan-in/out, LOC, complexity, centrality | Parallel |
| 10 | Layout | Graph + existing positions | Positions, LOD scenes | Parallel/chunked |
| 11 | Persist | Graph + positions | New revision in redb | Single writer |

### 6.2 File discovery rules

Include:

- Files with a supported extension (`.rs`, `.ts`, `.tsx`, `.js`, `.jsx`, `.mjs`, `.cjs`, `.mts`, `.cts`, `.py`, `.pyi`, `.java`, `.go`).
- Manifest files (`Cargo.toml`, `package.json`, `tsconfig.json`, `pyproject.toml`, `pom.xml`, `build.gradle`, `settings.gradle`, `gradle/libs.versions.toml`, `module-info.java`, `go.mod`, `go.work`, `go.sum`, `vendor/modules.txt`) even if not source, for package/dependency nodes.
- Files explicitly added by the user.

Exclude by default:

- `.git/`, `.hg/`, `.svn/`
- `node_modules/`, `target/`, `dist/`, `build/`, `out/`, `bin/`, `.gradle/`, `.idea/`, `.venv/`, `venv/`, `__pycache__/`, `.pytest_cache/`, `.mypy_cache/`, `.ruff_cache/`
- `vendor/`, `third_party/` (configurable; Go vendor is a boundary by default)
- minified files (`*.min.js`), generated files (configurable)
- files > 2 MB (skip with diagnostic; configurable)
- binary files

Precedence: built-in defaults < `.gitignore`/`.ignore` < VS Code `files.exclude`/`search.exclude` < `tessera.exclude`. A user “include” glob can override defaults for a path.

### 6.3 Parsing

- Tree-sitter grammars are pinned per engine release; grammar ABI compatibility is checked at build time.
- Each file is parsed from an in-memory buffer; no temporary files.
- Queries are compiled once per language and reused. Query captures map to `Definition`, `Import`, `Call`, `Reference`, `TypeRef`, `Relation`.
- Parse errors do not drop the whole file: the adapter walks the error-tolerant tree, extracts what it can, and records the first error range.
- Syntax highlighting for Code LOD uses tree-sitter captures, not a separate highlighter.

### 6.4 Qualified names

The canonical name is language-specific but stable:

- Rust: `crate_name::module::Type::method` (with `impl` disambiguator).
- TypeScript: `package_name::path/to/file::Class::method` for non-exported; `package_name::exportName` for exported public API. Both are stored: `qualifiedName` (structural) and `exportName` (if any).
- Python: `package.module::Class.method`.
- Java: `groupId:artifactId::com.example.foo::Class.method` (build module first, then package, then type). Overloads append `#<signatureHash>`.
- Go: `module/path/pkg::Type.Method` (package path, then receiver type). Package-level functions are `module/path/pkg::Func`.

Collisions are resolved with the disambiguator; the inspector shows the file path and signature so two same-named symbols are distinguishable.

### 6.5 Import resolution

Import resolution is a fixpoint:

1. Parse all imports into module requests.
2. Resolve each request against the package graph and language rules.
3. When a module resolution changes a symbol’s visibility/export set, re-run affected reference bindings.
4. Stop when no new bindings are produced or after 3 iterations; leftover requests become unresolved diagnostics.

Resolution is deterministic: file lists are sorted, maps use stable ordering, and no hash-map iteration order leaks into output.

### 6.6 Reference and call binding

For each call/reference site, the binder tries in order:

1. Local lexical scope (function parameters, locals, type parameters). Locals are not nodes, but can shadow names.
2. Enclosing type members (`self`, `this`).
3. Module/file imports and declarations.
4. Package exports and re-exports.
5. Workspace-wide unique symbol (only if the language allows it and the name is unambiguous).
6. External package boundary (if the import resolves to a dependency).
7. Otherwise unresolved.

A binding records the resolution strategy, which maps to `confidence` and `source`. At no point does a name-only match silently become `exact`.

### 6.7 Enrichment

**LSP providers**

- The engine can spawn a language server for batch enrichment in a separate child process, using the same workspace root and configuration as VS Code where possible.
- It requests document symbols and references in batches, with a per-symbol budget and cancellation.
- It respects the user’s setting `tessera.semantic.enrichment` (`off`, `on-demand`, `background`; default `on-demand`).
- It never blocks the base map: enrichment merges into the graph incrementally and edges upgrade from `syntactic` to `exact`.

**SCIP providers**

- If a `.scip` index exists or an indexer is configured, the engine imports it once per revision.
- SCIP gives exact definitions/references without spawning a server; preferred for CI-generated indexes.
- The importer maps SCIP symbols to our node IDs via file/range/qualified name; unmatched symbols are retained as `external` or dropped with a diagnostic.

**Budgeting**

- Default enrichment budget: 15% of one core, max 30 s per revision, max 50k reference queries. Configurable.
- Public/exported and high-fan-in symbols are enriched first.
- The inspector shows a “syntactic” badge until an edge is upgraded; the user can request “Resolve exactly” for a single node, which performs an on-demand LSP query.

### 6.8 Deduplication and aggregation

- Multiple syntactic matches for the same `(from, to, kind)` merge into one edge with `count` and up to 32 evidence ranges.
- Duplicate edges from different sources upgrade confidence: `exact` > `resolved` > `syntactic` > `heuristic`.
- Aggregate edges are computed only when building a scene:
  - Package→package: count of base edges crossing the boundary, grouped by kind family.
  - File→file: same.
  - Container self-edges are hidden.

---

## 7. Incremental updates

### 7.1 Change detection

- The extension computes a content hash (or uses the engine for large batches) and sends `files/changed` with paths + hashes.
- The engine compares hashes; unchanged files are skipped.
- Adds/deletes are handled as create/remove; renames are delete+add and are correlated by content hash for diff matching.

### 7.2 Incremental algorithm

```
changed = files whose hash differs
for f in changed:
    remove old nodes/edges with evidence or declaration in f
    parse f, produce new nodes/edges
    update file symbol table

affected_packages = packages containing changed files
affected_importers = reverse import edges into changed files
affected_refs = files with references to changed nodes (via reverse index)

re-resolve affected_importers + affected_refs (bounded by 2 hops)
recompute metrics for touched nodes
update layout: pin all unchanged positions; place new nodes; relax locally
persist delta; revision += 1
emit graph/delta
```

Worst case (a widely imported interface changes) re-resolves a large closure. The engine caps the closure at a configurable budget (default 20k nodes); beyond that it falls back to a full background re-index and serves a stale-but-marked graph until done.

### 7.3 Deletions and tombstones

- Deleted nodes are removed from the current graph but their positions are retained in a `tombstones` table for 30 days.
- Edges to deleted nodes are removed; the diff overlay can show them as removed ghosts using the base snapshot.
- If the same UID reappears (e.g., revert), it inherits its old position.

---

## 8. Metrics

Per node, computed from the graph and source:

```ts
interface NodeMetrics {
  loc: number;              // lines in the declaration body, excluding blanks/comments (approx)
  sloc: number;             // source lines
  complexity: number;       // cyclomatic approximation from branch nodes
  fanIn: number;            // distinct incoming reference/call sources
  fanOut: number;           // distinct outgoing targets
  instability: number;      // fanOut / (fanIn + fanOut), 0..1
  centrality: number;       // normalized PageRank on the reference graph (optional)
  churn30d: number | null;  // commits touching the range in 30 days (git, optional)
  testRefs: number;         // incoming test edges
}
```

- Complexity counts `if`, `else if`, `match`/`switch` arms, `for`, `while`, `loop`, `catch`, `&&`, `||`, `?`, `case`, `except`, comprehensions, Java `switch` expressions/patterns, Go `select`/`switch`/`range`; language adapters supply the node kinds. It is an approximation and is labeled as such.
- Metrics are recomputed for the affected closure, not the whole graph, on incremental updates.
- Churn requires git history; it is computed lazily for the visible/selected nodes, not during cold index.

---

## 9. Schemas

### 9.1 Graph snapshot

```ts
interface GraphSnapshot {
  apiVersion: 1;
  revision: Revision;
  workspaceFingerprint: string;
  roots: WorkspaceRoot[];
  packages: PackageSummary[];
  nodes: CodeNode[];          // paged in transport, complete in engine
  edges: CodeEdge[];          // paged in transport, complete in engine
  diagnostics: IndexDiagnostic[];
  stats: GraphStats;
}

interface WorkspaceRoot { id: NodeId; name: string; path: string; }
interface PackageSummary {
  id: NodeId;
  name: string;
  version: string | null;
  language: LanguageId;
  manifest: string;
  nodeCount: number;
  externalDependencies: { name: string; version: string | null }[];
}
interface GraphStats {
  files: number;
  nodes: number;
  edges: number;
  byKind: Record<NodeKind, number>;
  unresolved: number;
  parseErrors: number;
  indexMs: number;
}
```

### 9.2 Scene payload

The scene is what the webview actually draws; it is a projection, not the graph.

```ts
interface GraphScene {
  apiVersion: 1;
  revision: Revision;
  canvasId: string;
  level: "architecture" | "package" | "module" | "code";
  camera: CameraState;
  nodes: SceneNode[];
  edges: SceneEdge[];
  aggregates: AggregateEdge[];
  boundaries: BoundaryStub[];
  extent: Rect;
}

interface SceneNode {
  id: NodeId;
  kind: NodeKind;
  name: string;
  qualifiedName: string;
  x: number; y: number; w: number; h: number;
  parentId: NodeId | null;
  depth: number;
  flags: NodeFlags;
  visibility: Visibility;
  signature: string | null;
  codeLines: string[] | null;  // only at Code LOD
  metrics: Pick<NodeMetrics, "loc" | "complexity" | "fanIn" | "fanOut">;
  diff: DiffState | null;
  overlay: OverlayAnchorState | null;
}

interface SceneEdge {
  id: EdgeId;
  from: NodeId; to: NodeId;
  kind: EdgeKind;
  confidence: Confidence;
  points: [number, number][]; // routed polyline/bezier control points
  width: number;
  count: number;
}
```

### 9.3 Example graph fragment

```json
{
  "apiVersion": 1,
  "revision": 1842,
  "nodes": [
    {
      "id": "n_7f3a2c9e1b4d8065",
      "kind": "function",
      "name": "choose",
      "qualifiedName": "regex::literals::TSeq::choose",
      "language": "rust",
      "packageId": "n_pkg_regex",
      "parentId": "n_tsq",
      "file": "crates/regex/src/literals.rs",
      "range": { "start": { "line": 411, "character": 4 }, "end": { "line": 468, "character": 5 } },
      "signature": "fn choose(self, other: TSeq) -> TSeq",
      "visibility": "public",
      "flags": { "isTest": false, "isAsync": false, "isStatic": false, "isAbstract": false, "isGeneric": false, "isExternal": false, "isGenerated": false, "isEntrypoint": false, "isDeprecated": false },
      "metrics": { "loc": 58, "complexity": 9, "fanIn": 3, "fanOut": 5, "instability": 0.625, "centrality": 0.14, "churn30d": null, "testRefs": 2 },
      "contentHash": "b3:1a2b...",
      "displayHash": "b3:9c8d...",
      "external": null,
      "unresolved": false
    }
  ],
  "edges": [
    {
      "id": "e_4d2a1c9b7e60",
      "kind": "calls",
      "from": "n_7f3a2c9e1b4d8065",
      "to": "n_2b1c9e7a4f6d8031",
      "evidence": [
        {
          "file": "crates/regex/src/literals.rs",
          "range": { "start": { "line": 431, "character": 12 }, "end": { "line": 431, "character": 34 } },
          "snippetHash": "b3:77aa...",
          "relation": "call"
        }
      ],
      "confidence": "exact",
      "source": "lsp",
      "count": 1,
      "aggregate": false,
      "dynamic": false,
      "external": false,
      "label": null
    }
  ]
}
```

---

### 9.4 Wire-type index

Every type that crosses a process boundary is defined here, once. `packages/protocol` generates its TypeScript from the Rust definitions of these shapes; other documents name them and link here instead of repeating fields. Types already defined inline are listed for lookup, not redefined.

**Defined in this section**

```ts
// ---- aliases ----
type Iso8601 = string;                      // UTC, e.g. "2026-12-13T10:00:00Z"
type LanguageId = "rust" | "typescript" | "javascript" | "python" | "java" | "go";
interface Rect { x: number; y: number; w: number; h: number; }

// ---- handshake ----
interface InitializeParams {
  protocolVersion: number;
  clientInfo: { name: string; version: string };
  workspaceFolders: { name: string; uri: string }[];
  capabilities: { webview: boolean; lm: boolean; git: boolean };
  settings: Record<string, unknown>;        // resolved tessera.* values, engine-relevant subset
  limits?: { maxFileSizeKb?: number; maxNodes?: number };
  auth?: string;                            // socket token (06 §8.1); absent on stdio
}

interface InitializeResult {
  protocolVersion: number;
  engineVersion: string;
  capabilities: ("layout.incremental" | "diff.semantic" | "scip" | "lsp"
    | "mcp" | "export.svg" | "overlays")[];
  languages: LanguageId[];
  cache: { state: "cold" | "warm" | "stale"; revision: Revision | null };
}

// ---- indexing ----
interface FileChange {
  path: string;                             // workspace-relative POSIX
  kind: "created" | "changed" | "deleted" | "renamed";
  oldPath?: string;                         // present when kind is "renamed"
  contentHash?: string;                     // absent for "deleted"
}

interface IndexError {
  file: string | null;
  code: string;
  message: string;
  range?: SourceRange;
}

interface IndexStatus {
  state: "idle" | "indexing" | "ready" | "degraded" | "failed";
  revision: Revision | null;
  stage?: "discover" | "parse" | "resolve" | "enrich" | "layout" | "persist";
  counts: { files: number; nodes: number; edges: number };
  errors: IndexError[];
}

// ---- graph reads ----
interface NodeSummary {
  id: NodeId;
  kind: NodeKind;
  name: string;
  qualifiedName: string;
  file: string | null;
  range: SourceRange | null;
}

interface NodeDetail extends NodeSummary {
  signature: string | null;
  doc: string | null;
  visibility: Visibility;
  flags: NodeFlags;
  metrics: NodeMetrics;
  counts: { children: number; fanIn: number; fanOut: number };
}

interface GraphSnapshotPage {
  apiVersion: 1;
  revision: Revision;
  nodes: CodeNode[];
  edges: CodeEdge[];
  cursor: string | null;                    // null when done
  done: boolean;
}

interface Page {
  items: (CodeNode | CodeEdge)[];
  cursor: string | null;
  done: boolean;
}

interface NeighborResult {
  nodes: NodeSummary[];
  edges: CodeEdge[];
  truncated: boolean;                       // a bound in §10 was hit
}

interface SearchResult {
  results: NodeSummary[];
  total: number;                            // before limit
  truncated: boolean;
}

interface BlastResult {
  nodes: NodeSummary[];
  distances: Record<NodeId, number>;        // hops from the origin
  edges: CodeEdge[];
  truncated: boolean;
}

// ---- scenes and canvases ----
interface CanvasFilters {
  kinds: NodeKind[] | null;                 // null = all
  edgeKinds: EdgeKind[];
  visibility: Visibility | "all";
  languages: LanguageId[];
  tests: boolean;
  external: boolean;
  diff: DiffStatus | "all";
  heatmap: "none" | "complexity" | "churn" | "fanIn";
}

interface SceneRequest {
  canvasId: string;
  revision?: Revision;                      // omit for head
  camera: CameraState;                      // 04 §2, includes dpr
  level?: "architecture" | "package" | "module" | "code";  // hint; engine derives from camera.zoom
  filters: CanvasFilters;
  margin?: number;                          // world units of prefetch
}

interface CanvasSummary {
  id: string;
  title: string;
  rootIds: NodeId[];
  camera: CameraState;
  filters: CanvasFilters;
  pinned: boolean;
  createdAt: Iso8601;
  updatedAt: Iso8601;
}

interface CanvasContext {
  canvasId: string;
  camera: CameraState;
  selection: NodeId[];
  filters: CanvasFilters;
}

// ---- scene layers ----
interface AggregateEdge {
  from: NodeId;
  to: NodeId;
  kind: EdgeKind;                           // the base kind being rolled up
  count: number;
  confidence: Confidence;                   // weakest tier among the contributing edges
}

interface BoundaryStub {
  id: NodeId;                               // stable per (canvas, target)
  targetId: NodeId | null;                  // null when the target is outside the graph
  label: string;
  direction: "in" | "out";
  count: number;
}

// ---- diff ----
interface DiffRequest {
  base: string;                             // ref or sha
  head: string;                             // ref, sha, or "working"
  scope?: NodeId;
  includeWhitespace?: boolean;
  maxFiles?: number;                        // tessera.diff.maxFiles
}

type DiffStatus = "added" | "removed" | "modified" | "moved" | "renamed" | "unchanged" | "conflict";
type ChangeBit = "signature" | "body" | "visibility" | "documentation" | "flags";
type ChangeKind = ChangeBit | "mixed" | "none";

interface DiffState {
  status: DiffStatus;
  bits: ChangeBit[];                        // empty for added/removed/unchanged
}

interface ChangedScope {
  rootId: NodeId;
  kind: NodeKind;
  counts: { added: number; removed: number; modified: number; moved: number };
  childIds: NodeId[];
}

interface FileHunkSummary {
  file: string;
  hunks: number;
  added: number;
  removed: number;
  changedNodes: NodeId[];
}

interface GraphDiffSummary {
  base: { treeSha: string; label: string };
  head: { treeSha: string; label: string };
  stats: GraphDiff["stats"];
}

// ---- webview channel (message unions defined in 06 §10.2) ----
interface ThemeSnapshot {
  kind: "light" | "dark" | "hc";
  tokens: Record<string, string>;           // resolved CSS custom properties
  version: number;                          // bumps on every theme recompute
}

// ---- overlays ----
type OverlayKind = "explain" | "walkthrough" | "diff";

interface OverlayAnchorState {
  overlayPath: string;
  claimIds: string[];
  unanchored: boolean;                      // at least one claim failed validation
}

interface OverlaySummary {
  path: string;                             // workspace-relative
  kind: OverlayKind;
  title: string;
  baseRevision: Revision;
  model: string | null;
  generatedAt: Iso8601;
}

interface ValidationError {
  claimId: string | null;
  anchorIndex: number | null;
  code: "unknown-node" | "unknown-edge" | "range-outside-file" | "schema" | "duplicate";
  message: string;
}

interface ValidationResult {
  valid: boolean;
  errors: ValidationError[];
  unanchored: string[];                     // claim ids
}

interface ResolvedAnchor {
  anchor: { kind: "node" | "edge" | "range"; id?: NodeId; edgeId?: EdgeId; file?: string; range?: SourceRange };
  valid: boolean;
  resolved: { nodeId?: NodeId; edgeId?: EdgeId; file?: string; range?: SourceRange } | null;
  reason?: string;
}
```

**Defined elsewhere (lookup)**

| Type | Where |
|---|---|
| `NodeId`, `EdgeId`, `Revision` | §4 |
| `NodeKind` | §2.1 |
| `EdgeKind` | §3.1 |
| `Confidence` | §3.3 |
| `CodeNode`, `CodeEdge`, `Evidence` | §2.2, §3.2 |
| `NodeFlags`, `Visibility`, `SourceRange`, `Position` | §2.2–§2.3 |
| `NodeMetrics` | §8 |
| `GraphScene`, `SceneNode`, `SceneEdge`, `GraphSnapshot` | §9.1–§9.2 |
| `CameraState` | 04 §2 |
| `GraphDelta` | 06 §11 |
| `GraphDiff`, `NodeDiff`, `EdgeDiff` | 05 §6 |
| `AiContextPack`, `ContextSource` | 05 §12.3 |
| `ExplainOverlay`, `WalkthroughOverlay` | 05 §13, §14 |
| `GraphDiffSummary` | above (this section) |

**Rules**

- One definition, one home. A document that needs a field list links here; it does not restate it.
- Every field crossing a boundary is `readonly` in generated TypeScript and validated by a generated zod schema.
- Optional fields are optional because a caller may omit them, not because the engine may forget them.
- Non-normative examples live in `08 §A–§H` and are checked against these definitions by a fixture test.

---

## 10. Model invariants

These are enforced in code and tested:

1. Every node has a valid `id`, `kind`, `name`, `qualifiedName`, `language`.
2. Every non-external node with a `range` points inside an indexed file.
3. Every rendered edge has at least one evidence range, unless `aggregate` or `external`.
4. `from` and `to` exist in the same revision.
5. No edge is `exact` without an LSP/SCIP source.
6. `contentHash` changes when the declaration body changes; `id` does not (unless the declaration identity changes).
7. Qualified names are unique per package/kind/disambiguator.
8. Containment forms a tree (no cycles, single parent).
9. Aggregate edges are never persisted as base facts.
10. Deleting a node removes all incident edges or marks them removed in a diff snapshot.

Violations are graph-build errors: in development they panic; in production the node/edge is dropped and a diagnostic is recorded.

---

## 11. Testing the model

- **Golden graphs:** small fixture repos per language with an expected node/edge set (IDs excluded from golden text, matched by qualified name + kind + target).
- **Precision tests:** assert that exact edges are only produced with LSP/SCIP, and that heuristic edges are hidden by default.
- **Resolution tests:** imports, re-exports, glob imports, aliases, relative paths, monorepo paths, `__init__.py` re-exports, trait impls, JSX components, Java on-demand/static imports and overloads, Go module/package paths, `internal/` boundaries and interface satisfaction.
- **Java-specific:** records and components, sealed/permits, annotation types and `annotates`, JPMS `requires`/`exports`, Lombok diagnostics, multi-module Maven/Gradle dependency edges.
- **Go-specific:** embedded fields/promoted methods, interface method-set matching, pointer vs value receivers, build tags, `_test.go` packages, `vendor/` boundaries, `go.work` cross-module resolution.
- **Incremental equivalence:** after any sequence of edits, incremental state must equal a cold index of the final state (modulo revision IDs and positions).
- **Determinism:** two cold indexes of the same workspace produce byte-identical graph exports (sorted).
- **Performance:** node/edge counts and index time tracked on the reference corpus.

The model is the contract every other layer depends on; it gets the strictest tests.
